# Sealwax en français (ADR-033). Catalog source: en.ftl; a message left out here shows in English.
# French. Typography: U+00A0 before ":" and inside « », U+202F before ";", "?" and "!".

## The command registry: the main menu, the command palette and the keyboard shortcuts

category-navigation = Navigation
category-messages = Messages
category-compose = Rédaction
category-view = Affichage
category-general = Général
category-rules = Règles

main-menu = Menu principal
menu-help = Aide

action-next-message = Message suivant
action-previous-message = Message précédent
action-next-in-conversation = Message suivant de la conversation
action-previous-in-conversation = Message précédent de la conversation
action-scroll-message-down = Faire défiler le message vers le bas
action-scroll-message-up = Faire défiler le message vers le haut
action-open-message = Ouvrir le message
action-back-to-list = Retour à la liste
action-search = Rechercher
action-save-search = Enregistrer la recherche…
action-rename-search = Renommer la recherche…
action-remove-search = Supprimer la recherche
action-go-to-inbox = Aller à la boîte de réception
action-go-to-starred = Aller aux messages suivis
action-go-to-sent = Aller aux messages envoyés
action-go-to-drafts = Aller aux brouillons
action-go-to-all-inboxes = Aller à toutes les boîtes de réception
action-go-to-folder = Aller au dossier…
action-go-to-account = Aller au compte { $number }
action-archive = Archiver
action-delete = Supprimer
action-junk = Placer dans les indésirables
action-move-to = Déplacer vers…
action-star = Suivre ou ne plus suivre
action-mark-read = Marquer comme lu
action-mark-unread = Marquer comme non lu
action-mark-folder-read = Marquer le dossier comme lu
action-empty-trash = Vider la corbeille
action-new-folder = Nouveau dossier…
action-rename-folder = Renommer le dossier…
action-delete-folder = Supprimer le dossier…
action-load-older-mail = Charger les messages plus anciens…
action-stop-loading-older-mail = Arrêter le chargement des messages plus anciens
action-select = Sélectionner
action-undo = Annuler
action-print = Imprimer…
action-show-original = Afficher l’original
action-save-message = Enregistrer en .eml…
action-open-with-number = Ouvrir avec { $number }
action-unsubscribe = Se désabonner…
action-pin-sender = Épingler l’expéditeur
action-pin-domain = Épingler le domaine
action-unpin-sender = Ne plus épingler l’expéditeur
action-compose = Rédiger
action-reply = Répondre
action-reply-all = Répondre à tous
action-reply-sender = Répondre à l’expéditeur
action-forward = Transférer
action-forward-as-attachment = Transférer en pièce jointe
action-send = Envoyer
action-edit-draft = Modifier le brouillon
action-quick-reply = Réponse rapide
action-reply-in-composer = Ouvrir la réponse dans l’éditeur
action-attach-file = Joindre un fichier…
action-sign-message = Signer le message
action-encrypt-message = Chiffrer le message
action-attach-public-key = Joindre ma clé publique
action-show-cc-bcc = Ajouter Cc et Cci
action-discard-draft = Abandonner le brouillon
action-close-composer = Fermer l’éditeur
action-bold = Gras
action-italic = Italique
action-underline = Souligné
action-strikethrough = Barré
action-bulleted-list = Liste à puces
action-numbered-list = Liste numérotée
action-insert-link = Lien…
action-quote = Citation
action-indent = Augmenter le retrait
action-outdent = Diminuer le retrait
action-clear-formatting = Effacer la mise en forme
action-composer-undo = Annuler la saisie
action-composer-redo = Rétablir la saisie
action-paste-as-text = Coller en texte brut
action-expand-all = Déplier tous les messages
action-collapse-all = Replier tous les messages
action-show-images = Afficher les images
action-always-show-images = Toujours afficher les images de cet expéditeur
action-refresh = Actualiser
action-toggle-sidebar = Afficher ou masquer la barre latérale
action-toggle-reading-pane = Afficher ou masquer le volet de lecture
action-command-palette = Palette de commandes
action-group-by-sender = Grouper par expéditeur
action-group-by-domain = Grouper par domaine
action-group-by-conversation = Grouper par conversation
action-dont-group = Ne pas grouper
action-add-account = Ajouter un compte
action-move-account-up = Monter le compte
action-move-account-down = Descendre le compte
action-edit-account = Modifier le compte
action-edit-signature = Signature…
action-remove-account = Supprimer le compte
action-shortcuts = Raccourcis clavier
action-preferences = Préférences (config.toml)
action-customize-shortcuts = Personnaliser les raccourcis (keys.toml)
action-language = Langue…
action-rebuild-search-index = Reconstruire l’index de recherche
action-start-at-login = Lancer Sealwax à l’ouverture de session
action-export-backup = Exporter une sauvegarde…
action-restore-backup = Restaurer une sauvegarde…
action-default-mail-app = Faire de Sealwax l’application de messagerie par défaut…
action-user-guide = Guide d’utilisation
action-contact-support = Contacter l’assistance…
action-report-issue = Signaler un problème
action-about = À propos de Sealwax
action-check-for-updates = Rechercher des mises à jour…
action-quit = Quitter
action-pinned-senders = Expéditeurs épinglés…
action-edit-rules = Règles…
action-new-rule-from-message = Créer une règle à partir du message…
action-junk-sender = Toujours considérer cet expéditeur comme indésirable
action-trust-sender = Ne jamais considérer cet expéditeur comme indésirable
action-apply-rules = Appliquer les règles à ce dossier

## Mail commands on the selected messages

triage-not-junk = Non indésirable
triage-star = Suivre
triage-unstar = Ne plus suivre

## Buttons many dialogs share

dialog-cancel = Annuler
dialog-save = Enregistrer

## The Language dialog (Language… in the main menu)

language-heading = Langue
language-body = Les menus et les textes de Sealwax passent à la langue choisie au prochain démarrage de Sealwax. Le courrier que vous recevez ou écrivez n’est pas traduit.
language-choice = Langue
language-system = Système ({ $language })
language-saved = Langue enregistrée
language-saved-restart = Sealwax s’affichera en { $language } à son prochain démarrage
language-file-mistakes = config.toml contient des erreurs ; corrigez-les, puis choisissez à nouveau la langue
language-not-saved = La langue n’a pas pu être enregistrée dans config.toml

## The keyboard shortcuts dialog: where a command's keys work, under its title

shortcuts-in = { $place ->
    [panes] Dans la barre latérale, la liste des messages et le volet de lecture
    [list] Dans la liste des messages
    [reader] Dans le volet de lecture
    [composer] Dans l’éditeur
   *[mail] Dans la liste des messages et le volet de lecture
}
shortcuts-keys-in = { $keys } { $place ->
    [panes] dans la barre latérale, la liste des messages et le volet de lecture
    [list] dans la liste des messages
    [reader] dans le volet de lecture
    [composer] dans l’éditeur
   *[mail] dans la liste des messages et le volet de lecture
}
shortcuts-not-available = Pas encore disponible

## The command palette (Ctrl+Shift+P)

palette-placeholder = Saisissez une commande
palette-entry = Palette de commandes
palette-list = Commandes
palette-empty = Aucune commande correspondante

## Dates and times (app/src/dates.rs, app/src/reader/format.rs): the names and the order of
## a date's parts. The clock is always 24-hour (14:05), passed as { $time } or { $clock }.

date-weekday-short = { $weekday ->
    [1] lun.
    [2] mar.
    [3] mer.
    [4] jeu.
    [5] ven.
    [6] sam.
   *[7] dim.
}
date-weekday = { $weekday ->
    [1] lundi
    [2] mardi
    [3] mercredi
    [4] jeudi
    [5] vendredi
    [6] samedi
   *[7] dimanche
}
date-month-short = { $month ->
    [1] janv.
    [2] févr.
    [3] mars
    [4] avr.
    [5] mai
    [6] juin
    [7] juil.
    [8] août
    [9] sept.
    [10] oct.
    [11] nov.
   *[12] déc.
}
date-month = { $month ->
    [1] janvier
    [2] février
    [3] mars
    [4] avril
    [5] mai
    [6] juin
    [7] juillet
    [8] août
    [9] septembre
    [10] octobre
    [11] novembre
   *[12] décembre
}
date-day-month = { $day } { $month }
date-day-month-year = { $day } { $month } { $year }
date-long = { $day } { $month } { $year }
date-numeric = { $day }/{ $month }/{ $year }
date-line-today = { $time } ({ $ago })
date-ago-now = à l’instant
date-ago-minutes = il y a { $minutes } min
date-ago-hours = il y a { $hours } h
date-line-yesterday = Hier à { $time }
date-yesterday = Hier
date-line-week = { $weekday } à { $time }
date-line-year = { $date } à { $time }
date-line-future = { $date } à { $time }
date-full = { $weekday } { $date } à { $time } ({ $offset })

## The reader's header: recipients, attachments (app/src/reader/format.rs)

reader-to-undisclosed = à des destinataires non divulgués
reader-to-me = moi
reader-to = { $rest ->
    [0] à { $names }
    [one] à { $names } et { $rest } autre
   *[other] à { $names } et { $rest } autres
}
reader-type-file = FICH
reader-attachment-count = { $count ->
    [one] { $count } pièce jointe
   *[other] { $count } pièces jointes
}

## The certificate banner's Details dialog (status.rs)

status-details-close = Fermer
status-details-retry = Réessayer
status-details-heading = Pourquoi Sealwax a cessé de se connecter à { $name }
status-server-line = { $what } : { $host }, port { $port }, { $security }
status-server-imap = Courrier entrant (IMAP)
status-server-pop3 = Courrier entrant (POP3)
status-server-smtp = Courrier sortant (SMTP)
status-details-pinned = 
    Sealwax vérifie le certificat d’un serveur avant de s’y connecter, et { $host } ne présente plus le certificat auquel vous aviez fait confiance. { $host } se trouve sur cet ordinateur : le programme qui le fait fonctionner, comme Proton Mail Bridge, en a peut-être créé un nouveau, par exemple après avoir été réinstallé. Sealwax ne se connecte jamais à un serveur qu’il ne peut pas vérifier.

    Pour faire confiance au nouveau certificat, indiquez son empreinte SHA-256 dans la ligne du certificat du serveur dans accounts.toml (le guide d’utilisation explique comment), puis choisissez Réessayer.

    { $imap }
    { $smtp }
status-details-unverified =
    Sealwax vérifie le certificat d’un serveur avant de s’y connecter, et celui de { $host } ne peut plus être vérifié. Il a peut-être changé ou expiré, ou bien un réseau qui inspecte les connexions sécurisées, comme le font certains réseaux d’entreprise, d’école ou d’hôtel, s’interpose. Sealwax ne se connecte jamais à un serveur qu’il ne peut pas vérifier.

    Essayez un autre réseau, puis choisissez Réessayer. Si le problème persiste, interrogez votre fournisseur au sujet de son certificat.

    { $imap }
    { $smtp }

## Desktop notifications for new mail (notify.rs)

notify-archive = Archiver
notify-mark-read = Marquer comme lu
notify-count-title = Nouveaux messages
notify-gone = Le message a été déplacé ou supprimé
notify-unknown-sender = Expéditeur inconnu
notify-no-subject = (sans objet)
notify-new-messages = { $count ->
    [one] { $count } nouveau message
   *[other] { $count } nouveaux messages
}
notify-senders-two = { $first } et { $second }
notify-senders-three = { $first }, { $second } et { $third }
notify-senders-more = { $first }, { $second }, { $third } et { $others }
notify-others = { $count ->
    [one] { $count } autre
   *[other] { $count } autres
}

## Move to… and Go to Folder… (move_to.rs)

move-title = { $count ->
    [one] Déplacer { $count } message vers…
   *[other] Déplacer { $count } messages vers…
}
move-go-title = Aller au dossier…
move-all-inboxes = Toutes les boîtes de réception
move-list = Dossiers
move-empty = Aucun dossier correspondant
move-spoken-move = Déplacer vers { $title }
move-spoken-move-detail = Déplacer vers { $title }, { $detail }
move-spoken-go = Aller à { $title }
move-spoken-go-detail = Aller à { $title }, { $detail }
move-detail-account = { $detail } — { $account }

## Saved searches (saved_searches.rs)

saved-search-save-heading = Enregistrer la recherche
saved-search-limit = Sealwax conserve jusqu’à { $count } recherches ; supprimez-en une d’abord
saved-search-folder-gone = Le dossier de cette recherche n’existe plus ; supprimez la recherche ou enregistrez-la à nouveau
saved-search-rename-heading = Renommer « { $name } »
saved-search-rename = Renommer
saved-search-name = Nom

## Folders: New Folder, Rename and Delete (folders.rs)

folder-why-gone = Le dossier n’existe plus
folder-why-no-subfolders = Ce dossier ne peut pas avoir de sous-dossiers
folder-why-special = Les dossiers spéciaux gardent leur nom et leur place
folder-why-holds-special = Il contient un dossier spécial
folder-why-not-folder = Ce n’est pas un dossier
folder-why-no-account = Le compte n’existe plus
folder-why-closing = Sealwax est en cours de fermeture
folder-offline = { $name } est hors ligne. Ses dossiers pourront être modifiés une fois la connexion rétablie.
folder-new-heading = Nouveau dossier dans { $account }
folder-new-sub-heading = Nouveau sous-dossier dans « { $name } »
folder-rename-heading = Renommer « { $name } »
folder-create = Créer
folder-rename = Renommer
folder-delete = Supprimer
folder-name = Nom du dossier
folder-created = « { $name } » créé
folder-create-failed = Impossible de créer « { $name } » : { $why }
folder-renamed = « { $old } » renommé en « { $name } »
folder-rename-failed = Impossible de renommer « { $old } » : { $why }
folder-deleted = « { $name } » supprimé
folder-delete-failed = Impossible de supprimer « { $name } » : { $why }
folder-no-engine = Non connecté au moteur de messagerie
folder-delete-heading = Supprimer « { $name } » et tout son contenu ?
folder-delete-empty = { $place ->
    [local] Sealwax supprime définitivement « { $name } » de cet ordinateur. Il ne contient aucun message.
   *[server] Le serveur supprime définitivement « { $name } ». Il ne contient aucun message.
}
folder-delete-subfolders = { $place ->
    [local] Sealwax supprime définitivement « { $name } » et { $under } de cet ordinateur. Ils ne contiennent aucun message.
   *[server] Le serveur supprime définitivement « { $name } » et { $under }. Ils ne contiennent aucun message.
}
folder-delete-messages = { $place ->
    [local] Sealwax supprime définitivement de cet ordinateur « { $name } » et { $held } qu’il contient.
   *[server] Le serveur supprime définitivement « { $name } » et { $held } qu’il contient.
}
folder-delete-all = { $place ->
    [local] Sealwax supprime définitivement de cet ordinateur « { $name } », { $under } et { $held } qu’ils contiennent.
   *[server] Le serveur supprime définitivement « { $name } », { $under } et { $held } qu’ils contiennent.
}
folder-its-subfolders = { $count ->
    [one] son sous-dossier
   *[other] ses { $count } sous-dossiers
}
folder-the-messages = { $count ->
    [one] le message
   *[other] les { $count } messages
}
folder-name-empty = Saisissez un nom pour le dossier.
folder-name-delimiter = Un nom de dossier ne peut pas contenir « { $delimiter } » : ce caractère sépare les dossiers sur ce compte.
folder-name-wildcard = Un nom de dossier ne peut pas contenir « * » ni « % ».
folder-name-control = Un nom de dossier ne peut pas contenir de saut de ligne.
folder-name-taken = Un dossier porte déjà ce nom ici.
folder-name-hidden = Sealwax masque les dossiers portant ce nom : d’autres logiciels de messagerie y rangent leurs propres données.
folder-why-name-empty = saisissez un nom pour le dossier
folder-why-name-delimiter = un nom de dossier ne peut pas contenir « { $delimiter } » : ce caractère sépare les dossiers sur ce compte
folder-why-name-wildcard = un nom de dossier ne peut pas contenir « * » ni « % »
folder-why-name-control = un nom de dossier ne peut pas contenir de saut de ligne
folder-why-name-taken = un dossier porte déjà ce nom ici
folder-why-name-hidden = Sealwax masque les dossiers portant ce nom : d’autres logiciels de messagerie y rangent leurs propres données
folder-why-offline = le compte est hors ligne
folder-why-not-allowed = ce dossier ne peut pas être modifié de cette façon
folder-why-missing = le dossier n’existe plus
folder-why-refused = le serveur a répondu « { $text } »
folder-why-lost = la connexion a été perdue ; Sealwax relira les dossiers à la reconnexion
folder-why-store = la base de messages a rencontré une erreur

## Pinned senders (pins.rs)

pins-why-select = Sélectionnez un message
pins-why-unloaded = Les messages sélectionnés ne sont pas encore chargés
pins-why-sender-pinned = Cet expéditeur est épinglé
pins-why-group-sender = Groupez par expéditeur pour épingler un expéditeur
pins-why-domain-pinned = Ce domaine est épinglé
pins-why-group-domain = Groupez par domaine pour épingler un domaine
pins-why-group-not-pinned = Ce groupe n’est pas épinglé
pins-why-sender-is-pinned = L’expéditeur est épinglé
pins-why-no-domain = L’expéditeur n’a pas de domaine
pins-why-domain-is-pinned = Le domaine est épinglé
pins-why-sender-not-pinned = L’expéditeur n’est pas épinglé
pins-why-not-command = Ce n’est pas une commande d’épinglage
pins-n-senders = { $count } expéditeurs
pins-pinned = Vous avez épinglé { $who }
pins-pinned-until-read = Vous avez épinglé { $who } jusqu’à lecture
pins-keep-pinned = Garder épinglé
pins-unpinned = { $key } n’est plus épinglé
pins-removed = { $count } épinglages retirés
pins-undo = Annuler
pins-heading = Expéditeurs épinglés
pins-description = Leurs messages apparaissent en premier dans chaque boîte de réception et dans Toutes les boîtes de réception. Épinglez un expéditeur ou un domaine depuis le menu contextuel d’un message.
pins-none = Rien n’est épinglé
pins-none-hint = Choisissez « Épingler l’expéditeur » ou « Épingler le domaine » sur un message
pins-kind-sender = Expéditeur
pins-kind-domain = Domaine
pins-until-read = Jusqu’à lecture
pins-always = Toujours
pins-mode-tooltip = Combien de temps leurs messages restent en premier : jusqu’à ce que vous les lisiez, ou tant qu’ils sont dans la boîte de réception
pins-mode-label = Garder en premier
pins-unpin = Ne plus épingler

## The message list's right-click menu (message_menu.rs)

message-menu-label = Menu du message

## Load Older Mail… (older.rs, issue #59)

older-dialog-heading = Charger les messages plus anciens
older-dialog-body-folder = Sealwax télécharge depuis le serveur, en arrière-plan, les messages plus anciens de { $folder } : les en-têtes et l’aperçu de chaque message, puis le message entier quand vous l’ouvrez. Vous pouvez l’arrêter depuis le menu du dossier.
older-dialog-body-account = Sealwax télécharge depuis le serveur, en arrière-plan, les messages plus anciens de chaque dossier synchronisé de { $account } : les en-têtes et l’aperçu de chaque message, puis le message entier quand vous l’ouvrez. Vous pouvez l’arrêter depuis le menu du compte.
older-dialog-since = Jusqu’à cette date
older-dialog-day = Jour
older-dialog-month = Mois
older-dialog-year = Année
older-dialog-all = Tous les messages
older-dialog-load = Charger
older-started = Chargement des messages plus anciens…
older-done = { $count ->
    [one] { $account } : { $count } message plus ancien chargé
   *[other] { $account } : { $count } messages plus anciens chargés
}
older-stopped = { $count ->
    [one] { $account } : arrêté après { $count } message plus ancien
   *[other] { $account } : arrêté après { $count } messages plus anciens
}
older-why-pop3 = Les messages d’un compte POP3 sont tous sur cet ordinateur
older-why-not-loading = Aucun chargement de messages plus anciens en cours ici

## Mail commands: role folder names, toasts, tooltips (triage.rs)

folder-role-inbox = Boîte de réception
folder-role-drafts = Brouillons
folder-role-sent = Envoyés
folder-role-archive = Archives
folder-role-junk = Indésirables
folder-role-trash = Corbeille
triage-why-already-read = déjà lu
triage-why-already-unread = déjà non lu
triage-why-no-other-folder = le compte n’a pas d’autre dossier
triage-why-not-mail-action = ce n’est pas une action sur les messages
triage-why-already-archived = déjà archivé
triage-why-no-archive = le compte n’a pas de dossier Archives
triage-why-no-inbox = le compte n’a pas de boîte de réception
triage-why-no-junk = le compte n’a pas de dossier Indésirables
triage-why-already-there = déjà dans ce dossier
triage-why-no-folder-for-it = le compte n’a pas de dossier pour cela
triage-why-folders-gone = les dossiers des messages n’existent plus
triage-why-several-accounts = les messages sont répartis sur plusieurs comptes
triage-messages = { $count ->
    [one] { $count } message
   *[other] { $count } messages
}
triage-conversation-messages = { $count ->
    [one] { $count } message de la conversation
   *[other] { $count } messages de la conversation
}
triage-done-read = Marquage comme lu : { $n }
triage-done-unread = Marquage comme non lu : { $n }
triage-done-star = Vous suivez désormais { $n }
triage-done-unstar = Vous ne suivez plus { $n }
triage-done-archive = Vous avez archivé { $n }
triage-done-delete-for-good = Vous avez supprimé définitivement { $n }
triage-done-delete-moved = Vous avez placé { $n } dans le dossier { $folder }
triage-done-delete = Vous avez supprimé { $n }
triage-done-not-junk = Vous avez retiré { $n } des indésirables et remis dans la boîte de réception
triage-done-junk = Vous avez placé { $n } dans les indésirables
triage-done-move = Vous avez déplacé { $n } vers { $folder }
triage-another-folder = un autre dossier
triage-done-and-left = { $text }. { $left }
triage-left-already-archived = { $count ->
    [one] { $n } était déjà archivé
   *[other] { $n } étaient déjà archivés
}
triage-left-already-junk = { $count ->
    [one] { $n } était déjà dans les indésirables
   *[other] { $n } étaient déjà dans les indésirables
}
triage-left-already-in = { $count ->
    [one] { $n } était déjà dans { $folder }
   *[other] { $n } étaient déjà dans { $folder }
}
triage-left-no-archive = { $count ->
    [one] { $n } est resté à sa place : aucun dossier Archives
   *[other] { $n } sont restés à leur place : aucun dossier Archives
}
triage-left-no-junk = { $count ->
    [one] { $n } est resté à sa place : aucun dossier Indésirables
   *[other] { $n } sont restés à leur place : aucun dossier Indésirables
}
triage-left-no-messages-folder = { $count ->
    [one] { $n } est resté à sa place : { $folder } n’accepte pas de messages
   *[other] { $n } sont restés à leur place : { $folder } n’accepte pas de messages
}
triage-left-gone = { $count ->
    [one] { $n } avait déjà disparu
   *[other] { $n } avaient déjà disparu
}
triage-left-as-was = { $count ->
    [one] { $n } est resté tel quel
   *[other] { $n } sont restés tels quels
}
triage-folder-nothing-unread = Aucun message non lu dans { $name }
triage-folder-read = Marquage comme lu : { $n } dans { $name }
triage-trash-empty = La corbeille de { $account } est déjà vide
triage-trash-emptied = Corbeille de { $account } vidée — suppression définitive de { $n }
triage-undone = Annulé
triage-undone-and-lost = Annulé. { $text }
triage-lost-deleted = { $count ->
    [one] { $n } a été supprimé définitivement et ne peut pas être récupéré
   *[other] { $n } ont été supprimés définitivement et ne peuvent pas être récupérés
}
triage-lost-unknown = Impossible de retrouver { $n } pour annuler
triage-lost-read-below = Sur le serveur, l’état « lu » reste appliqué à { $n } plus loin dans le dossier
triage-lost-expunge-below = Sur le serveur, la suppression définitive reste effective pour { $n } plus loin dans le dossier
triage-notice-lead = { $text }. { $lead }
triage-store-failed = Impossible d’enregistrer la modification dans la base de messages
triage-nothing-to-change = Rien à modifier
triage-undo-failed = Impossible d’annuler la modification

triage-refused-flags = { $count ->
    [one] { $named ->
        [yes] { $account } : le serveur n’a pas modifié { $n } ; il est revenu à son état précédent
       *[no] Le serveur n’a pas modifié { $n } ; il est revenu à son état précédent
    }
   *[other] { $named ->
        [yes] { $account } : le serveur n’a pas modifié { $n } ; ils sont revenus à leur état précédent
       *[no] Le serveur n’a pas modifié { $n } ; ils sont revenus à leur état précédent
    }
}

triage-refused-move = { $count ->
    [one] { $named ->
        [yes] { $account } : le serveur n’a pas déplacé { $n } ; il est revenu à sa place
       *[no] Le serveur n’a pas déplacé { $n } ; il est revenu à sa place
    }
   *[other] { $named ->
        [yes] { $account } : le serveur n’a pas déplacé { $n } ; ils sont revenus à leur place
       *[no] Le serveur n’a pas déplacé { $n } ; ils sont revenus à leur place
    }
}

triage-refused-expunge = { $count ->
    [one] { $named ->
        [yes] { $account } : le serveur n’a pas supprimé { $n } ; il est revenu
       *[no] Le serveur n’a pas supprimé { $n } ; il est revenu
    }
   *[other] { $named ->
        [yes] { $account } : le serveur n’a pas supprimé { $n } ; ils sont revenus
       *[no] Le serveur n’a pas supprimé { $n } ; ils sont revenus
    }
}

triage-refused-folder-read = { $count ->
    [one] { $named ->
        [yes] { $account } : le serveur n’a pas marqué { $n } comme lu ; il est revenu à son état précédent
       *[no] Le serveur n’a pas marqué { $n } comme lu ; il est revenu à son état précédent
    }
   *[other] { $named ->
        [yes] { $account } : le serveur n’a pas marqué { $n } comme lus ; ils sont revenus à leur état précédent
       *[no] Le serveur n’a pas marqué { $n } comme lus ; ils sont revenus à leur état précédent
    }
}

triage-refused-copy = { $named ->
    [yes] { $account } : le serveur n’a pas copié { $n } là où une règle le demandait
   *[no] Le serveur n’a pas copié { $n } là où une règle le demandait
}

triage-refused-empty-trash = { $count ->
    [one] { $named ->
        [yes] { $account } : le serveur n’a pas supprimé { $n } plus loin dans la corbeille ; il s’y trouve toujours
       *[no] Le serveur n’a pas supprimé { $n } plus loin dans la corbeille ; il s’y trouve toujours
    }
   *[other] { $named ->
        [yes] { $account } : le serveur n’a pas supprimé { $n } plus loin dans la corbeille ; ils s’y trouvent toujours
       *[no] Le serveur n’a pas supprimé { $n } plus loin dans la corbeille ; ils s’y trouvent toujours
    }
}

## The application: toasts and headings (application.rs)

app-reconnecting = Reconnexion…
app-trying-again = Nouvelle tentative…
app-search-heading = Recherche
app-selection-not-loaded = Certains messages sélectionnés n’ont pas été chargés à temps ; rien n’a changé
app-conversation-not-loaded = Les messages de la conversation n’ont pas été chargés ; rien n’a changé
app-sender-not-loaded = Les messages de l’expéditeur n’ont pas été chargés ; rien n’a changé
app-selection-changed = La sélection a changé. Aucune action n’a été effectuée.
app-all-inboxes = Toutes les boîtes de réception
app-the-account = le compte
app-undo = Annuler
app-store-not-opened = Impossible d’ouvrir la base de messages : { $error }

## Rebuilding the search index, and the notice when the window closes (search.rs, background.rs)

app-index-rebuilding = Reconstruction de l’index de recherche…
app-index-failed = Impossible de reconstruire l’index de recherche
app-index-messages = { $count ->
    [one] { $count } message
   *[other] { $formatted } messages
}
app-index-rebuilt = Index de recherche reconstruit : { $messages } en { $seconds } s
mailbox-account-number = Compte { $number }
app-background-title = Sealwax reste actif
app-background-quit-key = Pour quitter, ouvrez Sealwax et appuyez sur { $key }.
app-background-quit-menu = Pour quitter, ouvrez Sealwax et choisissez Quitter dans son menu.
app-background-body = Les messages continuent de se synchroniser et les nouveaux messages sont toujours notifiés pendant que la fenêtre est fermée. { $quit } Pour quitter à chaque fermeture de la fenêtre, définissez enabled = false sous [background] dans config.toml.

## The main window: panes, buttons and empty states (window/mod.rs, window/empty.rs, window/tooltips.rs)

window-folders = Dossiers
window-new = Nouveau
window-new-message = Nouveau message
window-back-to-list = Retour à la liste
window-page-messages = Messages
window-page-message = Message
window-page-mail = Courrier
window-tooltip-keys = { $label } ({ $keys })
empty-folder-title = Aucun message
empty-folder-description = Les messages de ce dossier apparaissent ici.
empty-add-account = Ajouter un compte
empty-no-accounts-title = Aucun compte pour l’instant
empty-no-accounts-body = Ajoutez votre premier compte. Une adresse et un mot de passe, ou une connexion Microsoft, suffisent.
empty-palette-hint = ou appuyez sur { $keys } pour voir toutes les commandes
empty-palette-hint-unbound = ou ouvrez la palette de commandes pour voir toutes les commandes
empty-no-message-title = Aucun message sélectionné
empty-no-message-body = Choisissez un message dans la liste pour le lire ici.
empty-batch-title = Aucun message sélectionné
empty-batch-hint = Chaque action ici s’applique à tous. Échap quitte le mode sélection.
empty-messages-selected = { $count ->
    [one] { $count } message sélectionné
   *[other] { $count } messages sélectionnés
}
empty-group-count = { $count ->
    [one] { $count } message
   *[other] { $count } messages
}
empty-group-count-unread = { $count ->
    [one] { $count } message, { $unread ->
        [one] { $unread } non lu
       *[other] { $unread } non lus
    }
   *[other] { $count } messages, { $unread ->
        [one] { $unread } non lu
       *[other] { $unread } non lus
    }
}
empty-group-hint = { $counted }. Chaque action ici s’applique à tous ; Entrée les affiche.

## The banner above the window: problems with the keyring, the accounts and the network (window/banner.rs)

banner-no-keyring-title = Aucun trousseau de clés trouvé
banner-no-keyring-body = Les mots de passe et les connexions restent en mémoire jusqu’à la fermeture de Sealwax : vous devrez les saisir de nouveau la prochaine fois. Lancez un service compatible Secret Service, comme gnome-keyring, pour les conserver.
banner-certificate-title = Sealwax a cessé de se connecter à { $name }
banner-certificate-body = { $host } présente un certificat qui n’est plus vérifiable, et Sealwax ne se connecte jamais à un serveur qu’il ne peut pas vérifier. Un réseau qui inspecte les connexions sécurisées peut en être la cause : essayez un autre réseau, puis appuyez sur Réessayer.
banner-sign-in-title = { $name } vous demande de vous reconnecter
banner-sign-in-browser-body = Microsoft a mis fin à la session. Sealwax conserve vos messages ; rien ne se synchronise jusqu’à votre reconnexion.
banner-sign-in-password-body = Le serveur n’accepte plus le mot de passe enregistré dans Sealwax. Sealwax conserve vos messages ; rien ne se synchronise tant que vous ne l’avez pas saisi de nouveau.
banner-add-again-title = Le compte { $name } doit être ajouté de nouveau
banner-add-again-body = Un serveur enregistré pour ce compte n’appartient pas à Microsoft, et Sealwax ne transmet une connexion Microsoft qu’aux serveurs de Microsoft : il ne s’y connecte donc pas. Supprimez le compte (Supprimer le compte, dans le menu principal) et ajoutez-le de nouveau.
banner-sending-off-title = L’envoi est désactivé pour { $name }
banner-sending-off-body = Microsoft 365 a désactivé SMTP AUTH, le mécanisme par lequel les applications de messagerie envoient le courrier, pour cette boîte aux lettres ou pour son organisation : vos messages attendent donc dans la boîte d’envoi. Demandez à l’administrateur de votre organisation de l’activer pour votre boîte aux lettres ; Sealwax réessaiera de lui-même.
banner-quota-title = La boîte aux lettres de { $name } est pleine
banner-quota-body = Le serveur n’a plus de place pour de nouveaux messages : les messages entrants risquent d’être rejetés, et les modifications ne peuvent pas être enregistrées. Supprimez les messages inutiles, ou demandez plus d’espace à votre fournisseur.
banner-partial-title = Certains dossiers de { $name } ne sont pas à jour
banner-partial-body = Sealwax n’a pas pu les synchroniser. Les autres dossiers fonctionnent toujours, et Sealwax réessaie de lui-même.
banner-uncertain-title = Un message a peut-être été envoyé
banner-sent-copy-title = Un message envoyé n’est pas dans votre dossier Envoyés
banner-offline-title = Vous êtes hors ligne
banner-offline-body = Sealwax affiche les messages dont il dispose et se resynchronise au retour du réseau.
banner-offline-waiting-body = Sealwax affiche les messages dont il dispose, conserve vos modifications et les envoie au retour du réseau.
banner-unreachable-one-title = Impossible de joindre votre serveur de messagerie
banner-unreachable-title = Impossible de joindre vos serveurs de messagerie
banner-unreachable-body = Sealwax affiche les messages dont il dispose et réessaie de lui-même. Vérifiez votre connexion, ou essayez un autre réseau.
banner-unreachable-waiting-body = Sealwax affiche les messages dont il dispose, conserve vos modifications et réessaie de lui-même. Vérifiez votre connexion, ou essayez un autre réseau.
banner-waiting = { $count } en attente
banner-dismiss = Ignorer
banner-details = Détails
banner-retry = Réessayer
banner-try-again = Réessayer
banner-sign-in = Se connecter
banner-type-password = Saisir de nouveau le mot de passe
banner-choose = Choisir…
banner-open-file = Ouvrir le fichier
banner-more-sign-in = { $count ->
    [one] { $count } autre compte en a aussi besoin.
   *[other] { $count } autres comptes en ont aussi besoin.
}
banner-more-alike = { $count ->
    [one] { $count } autre compte a le même problème.
   *[other] { $count } autres comptes ont le même problème.
}
banner-more-problems = { $count ->
    [one] { $count } autre problème attend après celui-ci.
   *[other] { $count } autres problèmes attendent après celui-ci.
}
banner-body-more = { $body } { $more }

## The sidebar (window/sidebar.rs)

sidebar-status-synced = synchronisé
sidebar-status-syncing = synchronisation…
sidebar-status-offline = hors ligne
sidebar-status-needs-sign-in = connexion requise
sidebar-status-bad-certificate = certificat non valide
sidebar-status-add-again = à ajouter de nouveau
sidebar-status-sending-off = envoi désactivé
sidebar-status-quota-full = boîte pleine
sidebar-status-partial = synchronisation partielle
sidebar-status-loading-older = anciens messages { $percent } %
sidebar-summary-sign-in = connexion requise
sidebar-summary-add-again = ajout à refaire
sidebar-summary-all-synced = tout est synchronisé
sidebar-summary = { $accounts } · { $state }
sidebar-no-accounts = Aucun compte
sidebar-accounts = { $count ->
    [one] { $count } compte
   *[other] { $count } comptes
}
sidebar-unread-accounts = { $unread ->
    [one] { $unread } non lu
   *[other] { $unread } non lus
} · { $accounts }
sidebar-count-account = { $count } · { $account }
sidebar-all-inboxes = Toutes les boîtes de réception
sidebar-count-drafts = { $count ->
    [one] { $count } brouillon
   *[other] { $count } brouillons
}
sidebar-count-unread = { $count ->
    [one] { $count } non lu
   *[other] { $count } non lus
}
sidebar-folder-count = { $name }, { $count }
sidebar-folder-unread-below = { $count ->
    [one] { $name }, { $count } non lu avec ses sous-dossiers
   *[other] { $name }, { $count } non lus avec ses sous-dossiers
}
sidebar-rail-folder = { $folder } · { $account }
sidebar-account-label = { $name }, { $status }
sidebar-account-label-unread = { $unread ->
    [one] { $name }, { $status }, { $unread } non lu
   *[other] { $name }, { $status }, { $unread } non lus
}
sidebar-why-nothing-unread = Aucun message non lu ici
sidebar-new-subfolder = Nouveau sous-dossier…
sidebar-open-config = Ouvrir config.toml
sidebar-searches = Recherches
sidebar-saved-search = Recherche enregistrée { $name }
sidebar-more-folders = Autres dossiers
sidebar-more-folders-in = Autres dossiers de { $account }

## The message list: date sections (list/sections.rs)

list-section-pinned = Épinglés
list-section-today = Aujourd’hui
list-section-yesterday = Hier
list-section-this-week = Cette semaine
list-section-this-month = Ce mois-ci
list-section-older = Plus anciens

## The message list: rows, groups and suggestions (list/row.rs, list/groups.rs, list/suggestions.rs)

list-row-unread = Non lu
list-row-no-subject = sans objet
list-row-thread = { $count ->
    [one] { $count } messages
   *[other] { $count } messages
}
list-row-pinned-sender = expéditeur épinglé
list-row-starred = suivi
list-row-attachments = contient des pièces jointes
list-row-selected = Sélectionné
list-pinned-sender = Expéditeur épinglé
list-pinned = Épinglé
list-no-subject = (sans objet)
list-groups-senders = Expéditeurs
list-groups-conversations = Conversations
list-group-conversation-of = conversation de { $counted }
list-group-label = { $name }, { $key }, { $counted }, le plus récent : { $time }
list-group-label-pinned = { $name }, { $key }, { $counted }, le plus récent : { $time }, épinglé
list-group-count = { $count ->
    [one] { $count } message
   *[other] { $count } messages
}
list-group-count-unread = { $count ->
    [one] { $count } message, { $unread ->
        [one] { $unread } non lu
       *[other] { $unread } non lus
    }
   *[other] { $count } messages, { $unread ->
        [one] { $unread } non lu
       *[other] { $unread } non lus
    }
}
list-suggestions = Suggestions de recherche
list-suggestion-detail = { $count ->
    [one] { $address } · { $count } message
   *[other] { $address } · { $count } messages
}

## The message list: search, chips, empty states and Group by (list/mod.rs)

list-search-placeholder = Rechercher — from: has:attachment is:unread
list-search-label = Rechercher dans les messages
list-searching-all = Recherche dans tous les dossiers…
list-searching = Recherche…
list-no-results = Aucun résultat
list-results = { $count ->
    [one] { $count } résultat
   *[other] { $count } résultats
}
list-results-more = { $count }+ résultats
list-results-everywhere = { $counted } dans tous les dossiers
list-chip-all = Tous
list-chip-unread = Non lus
list-chip-starred = Suivis
list-chip-attachments = Pièces jointes
list-scope-caption = Rechercher dans
list-scope-all = Tous les dossiers
list-loading-older = Chargement des messages plus anciens…
list-empty-nothing-title = Aucun dossier
list-empty-nothing = Choisissez un dossier pour voir ses messages.
list-empty-search = Aucun message ne correspond à la recherche.
list-empty-unread-title = Aucun message non lu
list-empty-unread = Tout est lu ici.
list-empty-starred-title = Aucun message suivi
list-empty-starred = Les messages suivis apparaissent ici.
list-empty-attachments-title = Aucune pièce jointe
list-empty-attachments = Les messages avec des pièces jointes apparaissent ici.
list-empty-conversations = Les conversations des messages de ce dossier apparaissent ici.
list-empty-senders = Les expéditeurs des messages de ce dossier apparaissent ici.
list-group-by = Grouper par
list-group-none = Ne pas grouper
list-group-conversation = Conversation
list-group-sender = Expéditeur
list-group-domain = Domaine
list-group-tooltip-none = Grouper par : une ligne par message
list-group-tooltip-conversation = Grouper par : conversation
list-group-tooltip-sender = Grouper par : expéditeur
list-group-tooltip-domain = Grouper par : domaine
list-capped-conversations = Seules les { $count } conversations les plus récentes sont affichées. Lancez une recherche pour trouver les messages plus anciens.
list-capped-domains = Seuls les { $count } domaines les plus récents sont affichés. Lancez une recherche pour trouver les messages plus anciens.
list-capped-senders = Seuls les { $count } expéditeurs les plus récents sont affichés. Lancez une recherche pour trouver les messages plus anciens.

## The reading pane: the toolbar, the conversation and its message cards

reader-previous = Message précédent
reader-next = Message suivant
reader-more = Plus
reader-position = { $number } sur { $total }
reader-tooltip-keys = { $title } ({ $keys })
reader-tooltip-reason = { $named } — { $reason }

reader-no-subject = (Sans objet)
reader-details = Détails
reader-details-label = Détails
reader-details-from = De
reader-details-reply-to = Répondre à
reader-details-to = À
reader-details-cc = Cc
reader-details-date = Date
reader-details-list = Liste
reader-card-header-label = { $name }, { $date }, déplié
reader-text-label = Texte du message
reader-body-label = Corps du message

reader-fold = { $count ->
    [one] { $count } message antérieur
   *[other] { $count } messages antérieurs
}
reader-fold-label = { $count ->
    [one] { $count } message antérieur, replié ; l’afficher
   *[other] { $count } messages antérieurs, repliés ; les afficher
}
reader-conversation-size = { $count ->
    [one] { $count } message
   *[other] { $count } messages
}
reader-conversation-label = Conversation, { $size }
reader-conversation-announce = Conversation, { $size }, dépliés : { $expanded }
reader-row-label = { $sender }, { $time }, replié
reader-row-label-unread = { $sender }, { $time }, non lu, replié

reader-notice-gone = Ce message n’est plus là.
reader-notice-empty = Ce message n’a pas de texte.
reader-notice-not-downloaded = La suite de ce message n’a pas encore été téléchargée.
reader-downloading = Téléchargement…
reader-retry = Réessayer
reader-try-again = Réessayer
reader-text-fallback = Ce message est affiché en texte : sa vue mise en forme n’est pas disponible.
reader-text-no-sandbox = Ce message est affiché en texte : dans ce Flatpak, WebKit ne peut pas isoler sa vue mise en forme dans un bac à sable qui lui soit propre, donc Sealwax ne l’utilise pas.
reader-download-offline = Ce message n’a pas pu être téléchargé : le serveur de messagerie est injoignable.
reader-download-sign-in = Ce message n’a pas pu être téléchargé : le compte vous demande de vous reconnecter.
reader-download-gone = Ce message n’est plus sur le serveur.
reader-download-store = Ce message n’a pas pu être enregistré sur cet ordinateur.
reader-download-keyring = Ce message n’a pas pu être téléchargé : Sealwax n’a pas pu lire le mot de passe ou la connexion du compte dans votre trousseau de clés. Si le trousseau est verrouillé, déverrouillez-le et réessayez.
reader-download-other = Ce message n’a pas pu être téléchargé.

reader-reason-offline = le serveur de messagerie est injoignable
reader-reason-sign-in = le compte vous demande de vous reconnecter
reader-reason-gone = le message n’est plus sur le serveur
reader-reason-store = lecture impossible sur cet ordinateur
reader-reason-keyring = le mot de passe ou la connexion du compte n’a pas pu être lu dans votre trousseau de clés
reader-reason-download = téléchargement impossible
reader-reason-not-downloaded = le message n’a pas encore été téléchargé
reader-reason-unreadable = lecture impossible depuis le message
reader-reason-closed = le message n’est plus ouvert dans le volet de lecture

## Quoted text in a message

reader-quote-show = Afficher le texte cité
reader-quote-hide = Masquer le texte cité

## A message attached to another message, opened in the reading pane

reader-attached-bar = Message joint · { $name }
reader-attached-label = Message joint
reader-attached-back = Retour
reader-attached-back-tooltip = Revenir au message auquel il est joint
reader-attached-too-deep = Ce message est imbriqué trop profondément pour être ouvert ici.

## Links in a message that go somewhere other than they say

reader-link-disguised-title = L’adresse du lien est déguisée
reader-link-mismatch-title = Le texte du lien et sa destination diffèrent
reader-link-shows = Affiche <b>{ $shown }</b>
reader-link-says = Le texte indique <b>{ $text }</b>
reader-link-shows-plain = Affiche { $shown }
reader-link-says-plain = Le texte indique { $text }
reader-link-opens = Ouvre <b>{ $opens }</b>{ $path }
reader-link-announce = { $title }. { $said }. Ouvre { $opens }{ $path }
reader-link-ask-heading = Ouvrir ce lien ?
reader-link-ask-mismatch = Le texte du lien indique <b>{ $text }</b>, mais le lien ouvre <b>{ $target }</b>.
reader-link-ask-disguised = L’adresse du lien affiche d’abord <b>{ $shown }</b>, mais le lien ouvre <b>{ $target }</b>.
reader-link-open = Ouvrir

## The quick reply under a conversation

reader-quick-placeholder = Écrire une réponse…
reader-quick-label = Réponse rapide
reader-quick-reply = Répondre
reader-quick-reply-to = Répondre à { $name }
reader-quick-reply-to-others = { $rest ->
    [one] Répondre à { $name } et { $rest } autre
   *[other] Répondre à { $name } et { $rest } autres
}
reader-quick-expand = Passer à l’éditeur complet
reader-quick-expand-keys = Passer à l’éditeur complet avec { $keys }
reader-quick-send = Envoyer
reader-quick-send-label = Envoyer
reader-quick-send-tooltip = Envoyer

reader-card-reply = Répondre
reader-card-reply-all = Répondre à tous
reader-card-reply-sender = Répondre à l’expéditeur
reader-card-forward = Transférer
reader-card-edit-draft = Modifier le brouillon
reader-unsubscribe = Se désabonner
reader-unsubscribe-tooltip = Quitter cette liste de diffusion

## Pictures a message loads from the internet

remote-banner-label = Images distantes
remote-banner-text = Les images sont masquées pour que l’expéditeur ne sache pas que vous avez ouvert ce message.
remote-show-images = Afficher les images
remote-always = Toujours pour cet expéditeur
remote-no-sender = Ce message n’a pas d’adresse d’expéditeur
remote-always-tooltip = Afficher les images de cet expéditeur sans demander, dans tous ses messages
remote-sender-note-label = Images distantes
remote-sender-note-text = Les images de cet expéditeur sont toujours affichées.
remote-hide = Masquer
remote-hide-tooltip = Masquer à nouveau les images de cet expéditeur et demander d’abord

## Attachments

attachment-download-all = Tout télécharger
attachment-download-all-tooltip = Enregistrer toutes les pièces jointes dans un dossier
attachment-download-all-label = Tout télécharger
attachment-size-estimate = environ { $size }
attachment-open = Ouvrir
attachment-save = Enregistrer
attachment-cancel = Annuler
attachment-retry = Réessayer
attachment-open-named = Ouvrir { $name }
attachment-save-named = Enregistrer { $name }
attachment-cancel-named = Annuler le téléchargement de { $name }
attachment-retry-named = Relancer le téléchargement de { $name }
attachment-label = { $name }, { $kind }, { $size }
attachment-danger-label = { $name }, { $kind }, { $size }, impossible à ouvrir : { $warning }
attachment-downloading = Téléchargement…
attachment-danger-program = Sealwax n’ouvrira pas ce fichier : il peut lancer des programmes sur votre ordinateur. Enregistrez-le seulement si vous faites confiance à l’expéditeur.
attachment-danger-disguised = Sealwax n’ouvrira pas ce fichier : son nom masque son type réel. Enregistrez-le seulement si vous faites confiance à l’expéditeur.
attachment-save-title = Enregistrer la pièce jointe
attachment-folder-title = Télécharger toutes les pièces jointes
attachment-saved = { $name } enregistré
attachment-save-failed = Enregistrement impossible : { $error }
attachment-not-a-message = Lecture impossible en tant que message. Enregistrez le fichier pour l’examiner dans un autre programme.
attachment-copy-failed = Ouverture impossible : la copie sur cet ordinateur a échoué.
attachment-download-failed = Téléchargement impossible. { $reason }.
attachment-get-failed = Récupération impossible. { $reason }.
attachment-saved-none = Aucune pièce jointe n’a été enregistrée
attachment-saved-all = { $saved ->
    [one] { $saved } pièce jointe enregistrée dans { $place }
   *[other] { $saved } pièces jointes enregistrées dans { $place }
}
attachment-saved-some = { $saved ->
    [one] { $saved } pièce jointe sur { $total } enregistrée dans { $place }
   *[other] { $saved } pièces jointes sur { $total } enregistrées dans { $place }
}

## Encrypted and signed mail

protection-encrypted-smime = Ce message est chiffré. Sealwax ne sait pas encore lire les messages chiffrés en S/MIME.
protection-encrypted-flatpak = Ce message est chiffré. Dans le Flatpak, Sealwax n’a pas accès à votre trousseau GnuPG pour le déchiffrer ; le paquet Arch, si.
protection-encrypted-no-gnupg = Ce message est chiffré. Installez GnuPG pour le lire : Sealwax déchiffre avec votre trousseau de clés.
protection-encrypted-no-key = Ce message est chiffré. Aucune des clés secrètes de votre trousseau GnuPG ne permet de l’ouvrir.
protection-encrypted-failed = Ce message est chiffré. GnuPG n’a pas pu le déchiffrer : la phrase secrète a été annulée, ou le message est endommagé.
protection-signed-opaque = Ce message est signé d’une façon que Sealwax ne sait pas encore ouvrir : son texte ne peut donc pas être affiché.
protection-signed-not-checked = Signé · non vérifié
protection-signed-smime-tooltip = Sealwax ne sait pas encore vérifier les signatures S/MIME
protection-signed-flatpak-tooltip = Dans le Flatpak, Sealwax n’a pas accès à votre trousseau GnuPG
protection-signed-no-gnupg-tooltip = Installez GnuPG pour vérifier les signatures PGP
protection-signed-partial-tooltip = Seule une partie de ce message est signée : la signature n’est donc pas vérifiée
protection-signed-checked = Signé par { $signer } · vérifié
protection-signed-checked-tooltip = La signature est valide, et votre trousseau GnuPG garantit la clé ainsi que l’adresse de l’expéditeur qu’elle porte
protection-signed-unverified = Signé par { $signer } · clé non vérifiée
protection-signed-unverified-tooltip = La signature est valide, mais votre trousseau GnuPG ne garantit pas la clé, ou l’adresse de l’expéditeur qu’elle porte. Vérifiez l’empreinte de la clé avec l’expéditeur, puis certifiez-la dans GnuPG.
protection-signed-other = Signé par { $signer }, pas par l’expéditeur
protection-signed-other-tooltip = La signature est valide, mais la clé ne correspond pas à l’adresse de l’expéditeur
protection-signed-distrusted = Signé par { $signer } · une clé à laquelle vous ne faites pas confiance
protection-signed-distrusted-tooltip = Votre trousseau GnuPG indique de ne pas faire confiance à cette clé
protection-signed-bad = La signature ne correspond pas : le message a peut-être été modifié
protection-signed-bad-tooltip = Selon GnuPG, le contenu n’est pas celui qui a été signé
protection-signed-expired = Signé par { $signer } · expiré
protection-signed-expired-tooltip = La clé ou la signature a expiré
protection-signed-revoked = Signé par { $signer } · la clé est révoquée
protection-signed-revoked-tooltip = Le propriétaire de la clé l’a révoquée : ne vous fiez pas à cette signature
protection-signed-missing-key = Signé · la clé n’est pas dans votre trousseau
protection-signed-missing-key-tooltip = Importez la clé { $key } dans GnuPG pour vérifier la signature
protection-signed-error = Signé · vérification impossible
protection-signed-error-tooltip = GnuPG n’a pas pu vérifier cette signature
protection-decrypted = Chiffré · déchiffré avec votre clé
protection-decrypted-tooltip = Le texte déchiffré reste en mémoire : il n’est ni enregistré, ni indexé pour la recherche, ni cité dans les réponses
protection-left-out-unsigned = Le contenu hors de la partie signée n’est pas affiché
protection-left-out-unencrypted = Le texte hors de la partie chiffrée n’est pas affiché
protection-left-out-tooltip = N’importe qui peut ajouter des mots autour d’un texte signé ou chiffré. « Afficher l’original » montre le message entier
protection-note-label = { $text }. { $tooltip }.

## Print, Show Original and Save as .eml

export-no-subject = (Sans objet)
export-header-from = De
export-header-to = À
export-header-cc = Cc
export-header-date = Date
export-print-failed = Impossible d’imprimer le message : { $error }.
export-print-store-closed = la base de messages n’est pas ouverte
export-print-gone = il n’est plus là
export-print-no-filter = sa vue mise en forme n’est pas disponible
export-print-no-view = toutes les vues de message sont occupées
export-print-no-sandbox = dans ce Flatpak, WebKit ne peut pas l’isoler dans un bac à sable qui lui soit propre
export-print-layout = sa mise en page a échoué
export-print-header = son en-tête n’a pas pu être ajouté
export-print-refused = l’imprimante l’a refusé
export-print-not-downloaded = La suite de ce message n’a pas encore été téléchargée.
export-original-title = Message original
export-original-text-label = Message original
export-original-reading = Lecture du message…
export-original-downloading = Téléchargement du message original depuis le serveur…
export-original-failed = Impossible d’afficher l’original : { $reason }.
export-original-retry = Réessayer
export-original-save = Enregistrer en .eml…
export-original-save-tooltip = Enregistrer le message tel que le serveur le conserve
export-original-save-rest = Enregistrer en .eml…
export-original-cut = Seuls { $shown } sur { $total } sont affichés. Enregistrez le message en .eml pour le lire en entier.
export-save-title = Enregistrer le message
export-save-downloading = Téléchargement du message depuis le serveur…
export-save-done = { $name } enregistré
export-save-failed-reason = Impossible d’enregistrer le message : { $reason }.
export-save-failed = Impossible d’enregistrer le message : { $error }

## Open With: handing a message to another program

open-with-title = Ouvrir avec { $name }
open-with-downloading = Téléchargement du message depuis le serveur…
open-with-not-started = { $title } n’a pas démarré : { $reason }.
open-with-write-failed = le message n’a pas pu être écrit dans un fichier ({ $error })
open-with-not-found = Sealwax ne trouve pas le programme « { $program } » ; indiquez son chemin complet s’il n’est pas dans le PATH
open-with-denied = « { $program } » ne peut pas être lancé ; vérifiez qu’il s’agit bien d’un programme exécutable
open-with-start-failed = « { $program } » n’a pas pu être démarré ({ $error })

## Unsubscribe

unsubscribe-why-select = Sélectionnez un message
unsubscribe-why-conversation-no-link = Cette conversation n’a pas de lien de désabonnement
unsubscribe-why-conversation-not-loaded = Les messages de la conversation ne sont pas chargés
unsubscribe-why-sender-no-link = Les messages de cet expéditeur n’ont pas de lien de désabonnement
unsubscribe-why-sender-not-loaded = Les messages de l’expéditeur ne sont pas chargés
unsubscribe-why-selected-no-link = Les messages sélectionnés n’ont pas de lien de désabonnement
unsubscribe-why-selected-not-loaded = Certains messages sélectionnés ne sont pas chargés

unsubscribe-heading-one = Se désabonner de { $name } ?
unsubscribe-heading-many = { $count ->
    [one] Se désabonner de { $count } expéditeur ?
   *[other] Se désabonner de { $count } expéditeurs ?
}
unsubscribe-body-offer = Sealwax ne contacte l’expéditeur que lorsque vous choisissez « Se désabonner ».
unsubscribe-body = Sealwax ne contacte chaque expéditeur que lorsque vous choisissez « Se désabonner ». Les messages déjà reçus restent où ils sont.
unsubscribe-confirm = Se désabonner
unsubscribe-how-one-click = En un clic : Sealwax prévient { $host }
unsubscribe-how-mail = Par e-mail à { $address }, depuis { $sender }
unsubscribe-how-web = Sur la page de { $host }, dans votre navigateur
unsubscribe-how-none = Aucun moyen de désabonnement utilisable par Sealwax
unsubscribe-host-fallback = l’expéditeur
unsubscribe-mail-subject = Objet : { $subject }
unsubscribe-mail-text = Texte : { $text }
unsubscribe-row-done = Désabonnement effectué le { $day }. { $how }
unsubscribe-open-page = Ouvrir la page
unsubscribe-then-title = { $count ->
    [one] Son message ici
   *[other] Ses { $count } messages ici
}
unsubscribe-then-keep = Conserver
unsubscribe-then-archive = Archiver
unsubscribe-then-delete = Supprimer
unsubscribe-toast-one = Désabonnement effectué
unsubscribe-toast-many = { $count ->
    [one] Désabonnement effectué pour { $count } expéditeur
   *[other] Désabonnement effectué pour { $count } expéditeurs
}
unsubscribe-toast-failed = Désabonnement non effectué : la demande n’a pas abouti. Réessayez plus tard.
unsubscribe-toast-some = { $failed ->
    [one] Désabonnement effectué pour { $done } ; { $failed } demande n’a pas abouti. Réessayez plus tard.
   *[other] Désabonnement effectué pour { $done } ; { $failed } demandes n’ont pas abouti. Réessayez-les plus tard.
}

## The composer card: header, fields, toolbar and footer (app/src/composer/card.rs)

composer-new-message = Nouveau message
composer-title-reply = Répondre
composer-title-reply-all = Répondre à tous
composer-title-forward = Transférer
composer-title-draft = Brouillon
composer-from = De
composer-senders = Expéditeurs
composer-send-from = Envoyer depuis
composer-minimize = Réduire
composer-restore = Restaurer
composer-expand = Agrandir
composer-shrink = Rétrécir
composer-save-and-close = Enregistrer et fermer
composer-field-to = À
composer-field-cc = Cc
composer-field-bcc = Cci
composer-field-to-recipients = Destinataires
composer-field-cc-recipients = Destinataires en copie
composer-field-bcc-recipients = Destinataires en copie cachée
composer-subject = Objet
composer-style-paragraph = Paragraphe
composer-style-heading-1 = Titre 1
composer-style-heading-2 = Titre 2
composer-style-heading-3 = Titre 3
composer-style-preformatted = Préformaté
composer-paragraph-style = Style de paragraphe
composer-undo = Annuler
composer-send = Envoyer
composer-getting-message = Récupération du message…
composer-unsafe-filter = L’éditeur ne peut pas s’ouvrir en toute sécurité : son filtre de contenu n’a pas pu être compilé.
composer-unsafe-sandbox = L’éditeur ne peut pas s’ouvrir en toute sécurité : dans ce Flatpak, WebKit ne peut pas l’isoler dans un bac à sable qui lui soit propre.
composer-draft-saved = Brouillon enregistré à { $time }
composer-draft-not-saved = Brouillon non enregistré
composer-unsaved-heading = Le brouillon n’a pas été enregistré
composer-unsaved-body = Sealwax n’a pas pu enregistrer ce que vous avez écrit. Ce texte n’existe qu’ici : l’éditeur reste donc ouvert.
composer-unsaved-stay = Continuer la rédaction
composer-unsaved-retry = Réessayer
composer-unsaved-close = Fermer quand même
composer-unsaved-quit = Quitter quand même
composer-saving-heading = Enregistrement en cours
composer-saving-body = Un brouillon est encore en cours d’enregistrement, ou un fichier est encore en cours d’ajout.
composer-saving-stay = Laisser ouvert
composer-too-large-warning = Trop volumineux pour être envoyé : { $size } avec les pièces jointes ; le serveur de ce compte accepte au plus { $limit }
composer-lacking-heading = Certains fichiers n’ont pas pu être inclus
composer-lacking-body =
    { $names }

    { $count ->
        [one] Transférer sans ce fichier ? Pour l’inclure, transférez à nouveau le message quand Sealwax sera en ligne.
       *[other] Transférer sans ces fichiers ? Pour les inclure, transférez à nouveau le message quand Sealwax sera en ligne.
    }
composer-lacking-cancel = Annuler
composer-lacking-forward = Transférer sans les fichiers
composer-restored-warning = Ce message attendait d’être envoyé au moment de la sauvegarde. L’autre ordinateur l’a peut-être envoyé depuis.

## Toasts and errors in the composer

composer-attach-failed = Impossible de joindre { $name }
composer-attachments-store-closed = Impossible d’ajouter des pièces jointes tant que la base de messages n’est pas ouverte
composer-images-store-closed = Impossible d’ajouter des images tant que la base de messages n’est pas ouverte
composer-key-store-closed = Impossible de joindre votre clé tant que la base de messages n’est pas ouverte
composer-image-failed = Impossible d’ajouter l’image
composer-editor-stopped = L’éditeur s’est arrêté ; le brouillon tel qu’enregistré en dernier est conservé
composer-not-sent-stopped = Non envoyé : l’éditeur s’est arrêté, les derniers mots manquent peut-être. Fermez ce message et rouvrez-le depuis Brouillons.
composer-not-sent-not-ready = Non envoyé : l’éditeur n’est pas prêt. Réessayez dans un instant.
composer-signature-failed-plain = La signature HTML ne peut pas être utilisée : { $why } ; la signature en texte brut est utilisée à la place
composer-signature-failed-none = La signature HTML ne peut pas être utilisée : { $why } ; le message n’en a aucune
composer-fix-address = Corrigez ou supprimez d’abord l’adresse marquée en rouge
composer-add-recipient = Ajoutez d’abord un destinataire
composer-wait-attachments = Attendez que les pièces jointes soient ajoutées
composer-from-unsendable = Non envoyé : Sealwax ne peut pas encore envoyer depuis cette adresse d’expédition (avant le @, elle ne peut contenir que des lettres sans accents, des chiffres et des symboles comme . _ + -)
composer-not-sent-too-large = Non envoyé : { $size } dépasse ce qu’accepte le serveur de ce compte ({ $limit })
composer-discard-failed = Le brouillon n’a pas pu être abandonné

## Dialogs of the composer

composer-attach-files = Joindre des fichiers
composer-pick-key-heading = Quelle clé pour { $address } ?
composer-pick-key-body = Votre trousseau GnuPG contient plusieurs clés pour cette adresse, et n’en a vérifié aucune. Vérifiez l’empreinte avec le destinataire avant de choisir.
composer-pick-key-use = Utiliser cette clé
composer-discard-heading = Abandonner ce brouillon ?
composer-discard-body = Le message et ses pièces jointes seront supprimés.
composer-discard-confirm = Abandonner
composer-link-insert = Insérer un lien
composer-link-edit = Modifier le lien
composer-link-body = Une adresse web (http ou https) ou une adresse e-mail (mailto:).
composer-link-address = Adresse du lien
composer-link-remove = Supprimer le lien
composer-link-apply = Appliquer

## Recipient chips and suggestions (app/src/composer/recipients.rs)

composer-chip-remove = Retirer { $name }
composer-chip-invalid = { $address } : adresse non valide
composer-suggestion-detail = { $address } · { $count ->
        [one] { $count } message
       *[other] { $count } messages
    }

## Attachments (app/src/composer/attachments.rs)

composer-attachment-adding = Ajout…
composer-attachment-remove = Retirer la pièce jointe
composer-attachment-remove-named = Retirer { $name }

## The message body (app/src/composer/editor.rs)

composer-body = Corps du message

## Errors from the composer's mail store (app/src/composer/store_backend.rs), shown in the card

composer-error-quitting = Sealwax est en train de quitter
composer-error-store-closed = La base de messages n’est pas ouverte.
composer-error-no-account = Aucun compte depuis lequel envoyer. Ajoutez-en un d’abord.
composer-error-message-unreadable = Le message n’a pas pu être lu.
composer-error-message-gone = Le message n’existe plus.
composer-error-folder-gone = Le dossier du message n’existe plus.
composer-error-draft-unsaved = Le brouillon n’a pas pu être enregistré.
composer-error-download-failed = Le message n’a pas pu être téléchargé. Réessayez quand Sealwax sera en ligne.
composer-error-files-unsaved = Les fichiers du message n’ont pas pu être enregistrés sur cet ordinateur. Vérifiez que le disque n’est pas plein, puis réessayez.
composer-error-no-forward = Aucun message à transférer.
composer-error-draft-unreadable = Le brouillon n’a pas pu être lu.
composer-error-draft-gone = Ce brouillon n’existe plus : il a été envoyé ou abandonné.
composer-error-draft-sending = Ce message est en cours d’envoi ; Annuler, dans la fenêtre principale, permet de le récupérer.
composer-error-attach-message = Le message n’a pas pu être joint.
composer-error-not-a-draft = Ce message n’est pas un brouillon que Sealwax peut ouvrir.
composer-error-send-unsaved = Le brouillon n’a pas pu être enregistré, il n’a donc pas été envoyé.
composer-error-send-not-allowed = Ce brouillon ne peut pas être envoyé : il est en cours d’envoi, ou n’existe plus.
composer-error-queue-failed = Le message n’a pas pu être mis en file d’attente.
composer-error-no-server = Non envoyé : ce compte n’a aucun serveur d’envoi.
composer-error-already-sending = Ce message est déjà en cours d’envoi.
composer-signature-store-closed = la base de messages n’est pas encore ouverte
composer-signature-images-failed = ses images n’ont pas pu être enregistrées
composer-signature-store-failed = elle n’a pas pu être enregistrée
composer-signature-file-failed = le fichier n’a pas pu être lu
composer-signature-needs-store = les signatures HTML ont besoin de la base de messages

composer-save-store-closed = la base de messages n’est pas ouverte
composer-save-store-failed = la base de messages a rencontré une erreur
composer-save-being-sent = le brouillon est en cours d’envoi
composer-save-gone = le brouillon n’existe plus

## Sending a quick reply (app/src/compose_actions.rs)

compose-quick-not-sent = La réponse n’a pas été envoyée. { $why }
compose-quick-choose-key = Un destinataire a plusieurs clés : ouvrez la réponse dans l’éditeur pour en choisir une.
compose-quick-pgp-problem = { $problem }.

## Sending, Undo and sends of uncertain outcome (app/src/outbox.rs)

outbox-queued = Message en file d’attente
outbox-sent = Message envoyé
outbox-undone = Envoi annulé
outbox-undone-quick = Envoi annulé : la réponse est de retour sous sa conversation
outbox-undo = Annuler
outbox-open = Ouvrir
outbox-too-late-sent = Trop tard pour annuler : le message a été envoyé
outbox-too-late-uncertain = Trop tard pour annuler : le message a peut-être été envoyé
outbox-too-late-sending = Trop tard pour annuler : le message est en cours d’envoi
outbox-not-queued = Le message n’était pas en attente d’envoi
outbox-undo-failed = L’envoi n’a pas pu être annulé
outbox-record-failed = Sealwax n’a pas pu enregistrer votre réponse
outbox-already-dealt = Ce message a déjà été traité
outbox-sending-again = Nouvel envoi en cours
outbox-filed-as-sent = Classé comme envoyé
outbox-failed = Votre message n’a pas été envoyé : { $why }. Il est de retour dans vos brouillons.
outbox-failed-plain = Votre message n’a pas été envoyé. Il est de retour dans vos brouillons.
outbox-why-refused-recipients = le serveur a refusé { $count ->
        [one] { $count } destinataire
       *[other] { $count } destinataires
    }
outbox-why-too-large-limit = il dépasse la taille qu’accepte le serveur ({ $limit })
outbox-why-too-large = il dépasse la taille qu’accepte le serveur
outbox-why-refused = le serveur l’a refusé
outbox-why-sign-in = le compte vous demande de vous reconnecter
outbox-why-offline = le serveur de messagerie est injoignable
outbox-why-interrupted = Sealwax s’est arrêté pendant sa préparation
outbox-why-no-gnupg = GnuPG n’est pas disponible pour le signer ou le chiffrer
outbox-why-own-key-missing = vous n’avez aucune clé pour l’adresse d’envoi
outbox-why-own-key-unusable = votre clé pour l’adresse d’envoi ne peut ni signer ni chiffrer
outbox-why-own-key-several = vous avez plusieurs clés pour l’adresse d’envoi ; indiquez-en une avec pgp_key dans accounts.toml
outbox-why-missing-keys = { $count ->
        [one] { $count } destinataire n’a aucune clé pour le chiffrement
       *[other] { $count } destinataires n’ont aucune clé pour le chiffrement
    }
outbox-why-choose-key = la clé d’un destinataire doit être choisie
outbox-why-protect-failed = il n’a pas pu être signé ou chiffré ; la saisie de la phrase secrète a peut-être été annulée

## The question about a send that may have gone out (banner and dialog)

outbox-decide-heading = Le message a-t-il été envoyé ?
outbox-decide-later = Plus tard
outbox-answer-back-to-drafts = Remettre en brouillon
outbox-answer-was-sent = Il a été envoyé
outbox-answer-send-again = Renvoyer
outbox-cause-stopped = Sealwax s’est arrêté pendant l’envoi de { $what }, le serveur l’a donc peut-être reçu.
outbox-cause-no-reply = Le serveur n’a pas répondu quand Sealwax a envoyé { $what }, il l’a donc peut-être reçu.
outbox-cause-unreadable-reply = Sealwax n’a pas pu lire la réponse du serveur à l’envoi de { $what }, il ne peut donc pas savoir si le serveur l’a accepté.
outbox-cause-unknown = Sealwax n’a pas pu confirmer l’envoi de { $what }.
outbox-cause-restored = { $what } attendait d’être envoyé quand la sauvegarde a été faite, l’autre ordinateur l’a donc peut-être envoyé depuis.
outbox-banner = { $cause } Regardez dans votre dossier Envoyés, ou demandez à un destinataire, avant de le renvoyer.
outbox-decide-body =
    { $cause } Regardez dans votre dossier Envoyés, ou demandez à un destinataire.

    Renvoyer envoie le même message, que ses destinataires risquent alors de recevoir deux fois. Il a été envoyé le classe comme envoyé. Remettre en brouillon l’ouvre, pour le modifier ou l’envoyer plus tard.
outbox-subject-quoted = « { $subject } »
outbox-subject-none = un message sans objet
outbox-described-account-when = { $subject } de { $account } ({ $when })
outbox-described-account = { $subject } de { $account }
outbox-described-when = { $subject } ({ $when })
outbox-when-today = aujourd’hui à { $clock }
outbox-when-yesterday = hier à { $clock }
outbox-when-day = le { $day } à { $clock }

## A sent message whose copy isn't in the Sent folder (banner and dialog)

outbox-copy-no-folder = { $what } a été envoyé, mais le compte n’a aucun dossier Envoyés où en garder une copie.
outbox-copy-quota = { $what } a été envoyé, mais la boîte aux lettres est trop pleine pour en garder une copie.
outbox-copy-refused = { $what } a été envoyé, mais le serveur refuse d’en garder une copie.
outbox-copy-unreadable = { $what } a été envoyé, mais la copie gardée sur cet ordinateur est illisible.
outbox-copy-delayed = { $what } a été envoyé, mais sa copie n’a pas encore été enregistrée dans le dossier Envoyés.
outbox-copy-banner = { $cause } Sealwax continue d’essayer.
outbox-copy-heading = Que faire de ce message envoyé ?
outbox-copy-body =
    { $cause } Ses destinataires ne sont pas concernés. Sealwax garde le message et réessaie toutes les demi-heures.

    Réessayer l’enregistrement le fait tout de suite. Il enregistre seulement la copie et ne renvoie pas le message. Enregistrer dans un fichier… garde une copie à l’endroit de votre choix. Ne pas le garder supprime le message de cet ordinateur, et il n’en existe peut-être aucune autre copie.
outbox-copy-try-again = Réessayer l’enregistrement
outbox-copy-save = Enregistrer dans un fichier…
outbox-copy-discard = Ne pas le garder
outbox-copy-position = Message { $at } sur { $count }
outbox-copy-next = Message suivant

## Rules: a rule in one line, and the toasts and banner words of Apply Rules, Always Junk and Never Junk (app/src/rules/text.rs)

rules-condition-field = { $field } { $operator } { $value }
rules-condition-size-over = Taille supérieure à { $size }
rules-condition-size-under = Taille inférieure à { $size }
rules-size-bytes = { $amount } octets
rules-size-kb = { $amount } Ko
rules-size-mb = { $amount } Mo
rules-folder-missing = { $name } (introuvable)

rules-field-from = De
rules-field-to = À
rules-field-cc = Cc
rules-field-to-or-cc = À ou Cc
rules-field-subject = Objet
rules-field-list-id = List-Id
rules-field-reply-to = Reply-To
rules-field-header = Un en-tête…
rules-field-size = Taille

rules-operator-contains = contient
rules-operator-not-contains = ne contient pas
rules-operator-is = est
rules-operator-is-not = n’est pas
rules-operator-begins-with = commence par
rules-operator-ends-with = se termine par
rules-operator-matches = correspond à

rules-action-move-to = Déplacer vers { $folder }
rules-action-copy-to = Copier vers { $folder }
rules-action-mark-read = Marquer comme lu
rules-action-star = Suivre
rules-action-junk = Placer dans les indésirables
rules-action-not-junk = Non indésirable
rules-action-delete = Supprimer
rules-action-stop = Arrêter

rules-join-and = { $left } et { $right }
rules-join-or = { $left } ou { $right }
rules-join-actions = { $left }, { $right }
rules-summary = { $conditions } → { $actions }
rules-summary-every-message = Tous les messages
rules-summary-nothing = rien
rules-unnamed = Règle sans nom

rules-script-error = Ligne { $line }, colonne { $column } : { $message }
rules-problem-file = Le fichier des règles est illisible : il doit s’agir de texte UTF-8 d’au plus 1 Mio
rules-problem-store = La base de messages n’a pas pu être lue
rules-failed-title = Les règles de { $account } ne peuvent pas s’exécuter
rules-failed-body = { $problem }. Aucune règle ne s’exécute tant que le fichier des règles n’est pas corrigé.

rules-applying = Application des règles à { $folder }…
rules-applied-none = Aucune règle ne correspond dans { $folder }
rules-applied-changed = { $count ->
    [one] Les règles ont modifié { $count } message dans { $folder }
   *[other] Les règles ont modifié { $count } messages dans { $folder }
}
rules-applied-failed = Les règles ne se sont pas exécutées. { $problem }

rules-rule-applying = Application de « { $name } » à { $folder }…
rules-rule-applied-none = Aucun message de { $folder } ne correspond à « { $name } »
rules-rule-applied-moved = { $count ->
    [one] { $count } message déplacé de { $folder } vers { $to }
   *[other] { $count } messages déplacés de { $folder } vers { $to }
}
rules-rule-applied-changed = { $count ->
    [one] « { $name } » a modifié { $count } message dans { $folder }
   *[other] « { $name } » a modifié { $count } messages dans { $folder }
}
rules-rule-applied-failed = La règle « { $name } » ne s’est pas exécutée. { $problem }
rules-moved-to-junk = Indésirables
rules-moved-to-trash = Corbeille

rules-listed-always = Les messages de { $address } iront désormais dans les indésirables
rules-listed-always-already = Les messages de { $address } vont déjà dans les indésirables
rules-listed-never = Les messages de { $address } n’iront plus dans les indésirables
rules-listed-never-already = Les messages de { $address } sont déjà tenus hors des indésirables
rules-always-junk-from = Toujours considérer { $address } comme indésirable
rules-always-junk-from-sender = Toujours considérer cet expéditeur comme indésirable
rules-never-junk-from = Ne jamais considérer { $address } comme indésirable
rules-never-junk-from-sender = Ne jamais considérer cet expéditeur comme indésirable
rules-dialog-title = Règles de { $account }

## The Rules dialog (app/src/rules/dialog.rs)

rules-dialog-rules = Règles
rules-dialog-always-junk = Toujours indésirable
rules-dialog-always-junk-description = Les messages de ces expéditeurs vont dans les indésirables.
rules-dialog-never-junk = Jamais indésirable
rules-dialog-never-junk-description = Les messages de ces expéditeurs arrivés dans les indésirables retournent dans la boîte de réception.
rules-dialog-rules-file = Fichier des règles
rules-dialog-rules-list = Règles
rules-dialog-always-junk-list = Toujours indésirable
rules-dialog-never-junk-list = Jamais indésirable
rules-dialog-apply-list = Appliquer les règles
rules-dialog-new-rule = Nouvelle règle
rules-dialog-edit-rule = Modifier la règle
rules-dialog-unreadable-title = Le fichier des règles est illisible
rules-dialog-unreadable-description = { $why }. Corrigez l’erreur dans le fichier, ou supprimez le fichier pour repartir de zéro.
rules-dialog-hand-edited-title = Modifié à la main
rules-dialog-hand-edited-description = Certaines parties du fichier des règles sont du Sieve écrit à la main. Elles s’exécutent telles quelles, à leur place parmi les règles ; modifiez-les dans le fichier.
rules-dialog-open-file = Ouvrir le fichier
rules-dialog-apply-title = Appliquer à un dossier…
rules-dialog-apply-subtitle = Exécuter maintenant ces règles sur les messages d’un dossier
rules-dialog-empty-title = Aucune règle pour l’instant
rules-dialog-empty-subtitle = Nouvelle règle en ajoute une ; Créer une règle à partir du message, dans le menu d’un message, en remplit une à partir de celui-ci.
rules-dialog-hand-written-title = Écrit à la main
rules-dialog-hand-written-lines = { $count ->
    [one] { $count } ligne de Sieve que cette fenêtre n’affiche pas
   *[other] { $count } lignes de Sieve que cette fenêtre n’affiche pas
}
rules-dialog-on-or-off = Activée ou désactivée
rules-dialog-move-up = Monter
rules-dialog-move-down = Descendre
rules-dialog-edit = Modifier
rules-dialog-delete = Supprimer
rules-dialog-whole-domain = Toutes les adresses de ce domaine
rules-dialog-remove = Retirer
rules-dialog-remove-sender = Retirer { $sender }
rules-dialog-add-sender = Ajouter une adresse ou un domaine
rules-dialog-not-added = { $typed } n’est ni une adresse ni un domaine, ou figure déjà dans la liste
rules-dialog-deleted = Règle « { $name } » supprimée
rules-dialog-undo = Annuler
rules-dialog-folders = Dossiers
rules-dialog-apply-page-title = Appliquer les règles à un dossier
rules-dialog-apply-caption = Les règles s’exécutent sur chaque message du dossier, comme s’il venait d’y arriver.
rules-dialog-changed-outside = Le fichier des règles a été modifié en dehors de Sealwax ; il est affiché dans son état actuel
rules-dialog-save-failed = Les règles n’ont pas pu être enregistrées
rules-dialog-back = Retour

## The rule editor (app/src/rules/editor.rs, draft.rs)

rules-editor-name = Nom
rules-editor-conditions = Conditions
rules-editor-actions = Actions
rules-editor-if = Si le message remplit
rules-editor-all = toutes les
rules-editor-any = au moins une des
rules-editor-of-the-following = conditions suivantes :
rules-editor-all-or-any = Toutes ou au moins une
rules-editor-every = Aucune condition : la règle s’applique à tous les messages.
rules-editor-save = Enregistrer
rules-editor-add-condition = Ajouter une condition
rules-editor-add-action = Ajouter une action
rules-editor-field = Champ
rules-editor-header-name = Nom de l’en-tête
rules-editor-operator = Opérateur
rules-editor-value = Valeur
rules-editor-over-or-under = Supérieure ou inférieure
rules-editor-is-over = est supérieure à
rules-editor-is-under = est inférieure à
rules-editor-size = Taille
rules-editor-unit = Unité
rules-editor-remove-condition = Retirer la condition
rules-unit-bytes = octets
rules-unit-kb = Ko
rules-unit-mb = Mo
rules-editor-action = Action
rules-editor-folder = Dossier
rules-editor-remove-action = Retirer l’action
rules-editor-no-folder = Choisir un dossier
rules-choice-move-to = Déplacer vers un dossier
rules-choice-copy-to = Copier vers un dossier
rules-choice-mark-read = Marquer comme lu
rules-choice-star = Suivre
rules-choice-junk = Placer dans les indésirables
rules-choice-not-junk = Non indésirable
rules-choice-delete = Supprimer
rules-choice-stop = Ne plus appliquer d’autres règles
rules-problem-no-action = Ajoutez une action
rules-problem-no-folder = Choisissez un dossier pour chaque déplacement et chaque copie
rules-problem-no-header-name = Saisissez le nom de l’en-tête
rules-problem-bad-header-name = Le nom d’un en-tête ne peut contenir ni espaces, ni deux-points, ni accents
rules-problem-no-value = Saisissez une valeur pour chaque condition
rules-problem-bad-size = Saisissez la taille sous forme de nombre entier

## Rules in the window (app/src/rules/mod.rs)

rules-why-closing = Sealwax est en cours de fermeture
rules-why-choose-folder = Choisissez un seul dossier
rules-why-folder-gone = Le dossier n’existe plus
rules-why-no-messages = Ce dossier ne contient aucun message
rules-why-only-set-up = Seuls les comptes configurés dans Sealwax ont des règles
rules-why-no-list = Il n’y a pas de liste des messages
rules-why-select = Sélectionnez un message
rules-why-not-loaded = Certains messages sélectionnés ne sont pas chargés
rules-why-no-sender = Le message n’a pas d’adresse d’expéditeur
rules-why-many-senders = Les messages viennent de plusieurs expéditeurs
rules-why-many-accounts = Les messages appartiennent à plusieurs comptes
rules-why-no-account = Aucun compte n’a de règles
rules-why-no-junk = Le compte n’a pas de dossier Indésirables
rules-why-no-inbox = Le compte n’a pas de boîte de réception
rules-why-not-rules = Ce n’est pas une commande de règles
rules-not-listed-unreadable = { $address } n’a pas été ajouté : le fichier des règles est illisible
rules-not-listed-changed = { $address } n’a pas été ajouté : le fichier des règles a été modifié entre-temps
rules-not-listed-unsaved = { $address } n’a pas été ajouté : le fichier des règles n’a pas pu être enregistré
rules-open-file = Ouvrir le fichier
rules-undo = Annuler
rules-undone = Annulé
rules-undo-failed = Le fichier des règles n’a pas pu être rétabli
rules-no-engine = Non connecté au moteur de messagerie
rules-open-failed = Impossible d’ouvrir le fichier des règles : { $why }
rules-rename-not-followed = Les règles qui classent dans « { $folder } » le désignent toujours par son ancien nom : le fichier des règles ne peut pas être modifié

## Keyboard shortcut file problems (ui-model/src/keymap.rs): shown when keys.toml has mistakes

keymap-grabber-input-method = le changement de méthode de saisie de fcitx5
keymap-grabber-unicode-entry = la saisie Unicode de fcitx5
keymap-grabber-preedit = le basculement de la pré-édition intégrée de fcitx5
keymap-grabber-system = le système
keymap-grabber-window-switching = le changement de fenêtre
keymap-grabber-screenshot = la capture d’écran d’Omarchy
keymap-grabber-screen-recording = l’enregistrement d’écran d’Omarchy
keymap-grabber-virtual-terminals = le changement de terminal virtuel
keymap-layout-us = US
keymap-layout-norwegian = norvégienne
keymap-layouts-one = disposition { $name }
keymap-layouts-two = dispositions { $first } et { $second }

keymap-fault-super = « { $key } » utilise Super, réservée à Hyprland
keymap-fault-altgr = « { $key } » nécessite AltGr avec la disposition { $layout } ; choisissez une touche que les dispositions US et norvégienne tapent sans elle
keymap-fault-missing = « { $key } » n’existe pas dans la disposition { $layout }
keymap-fault-shifted-symbol = « { $key } » ajoute Maj à un chiffre ou à un symbole, ce qui tape un autre symbole ; écrivez directement le symbole, par exemple question pour « ? »
keymap-fault-one-key-in-composer = « { $key } » n’a ni Ctrl ni Alt ; l’éditeur garde ses lettres, ses touches doivent donc comporter Ctrl ou Alt (les touches F font exception)
keymap-fault-grabbed = « { $key } » n’atteint jamais Sealwax : { $by } l’intercepte
keymap-fault-focus-key = « { $key } » déplace le focus clavier ou ouvre un menu
keymap-fault-text-key = « { $key } » est une touche propre aux champs de texte ou à l’éditeur, et l’attribuer avec Ctrl à une commande disponible partout la leur retirerait

keymap-unknown-action = action inconnue { $name }{ $hint }
keymap-hint-without-group =  ; écrivez-la sans son groupe, sous la forme { $name }
keymap-not-a-list = { $name } prend une liste de touches entre crochets, par exemple { $name } = ["<Control>k"]
keymap-not-a-string = une touche est une chaîne entre guillemets, par exemple "e" ou "<Control>e", et non { $found }
keymap-not-a-key = « { $written } » n’est pas une touche ; une touche s’écrit par exemple e, <Shift>i, <Control>r, F5 ou g i
keymap-too-many-keys = « { $written } » compte plus de deux touches ; une séquence en compte deux, par exemple g i
keymap-listed-twice = « { $written } » figure deux fois pour { $name }
keymap-taken-line = « { $written } » est aussi attribuée à { $owner } à la ligne { $line }
keymap-taken-list-key = « { $written } » est la touche propre à la liste des messages pour { $title } ; choisissez une autre touche
keymap-taken = « { $written } » est déjà la touche de { $owner } ({ $name }) ; retirez-la d’abord avec { $name } = []
keymap-prefix-starts-with = « { $written } » commence par { $first }, qui est la touche de { $owner } ({ $name }) ; une touche ne peut pas aussi commencer une séquence
keymap-prefix-sequence = « { $written } » commence la séquence { $sequence } de { $owner } ({ $name }) ; choisissez une autre touche
keymap-only-f-keys = { $name } n’aurait que des touches F, que beaucoup de claviers envoient comme touches multimédias sans Fn enfoncée ; ajoutez une touche qui n’en est pas une
keymap-no-unshifted = chaque touche de { $name } demande Maj pour son symbole ({ $layouts }) ; ajoutez-en une qui n’en a pas besoin, comme une lettre ou une touche avec Ctrl

keymap-problem-key = { $action } : { $problem }
keymap-problem-taken = { $action } : « { $key } » est aussi { $other }
keymap-problem-taken-list = { $action } : « { $key } » est aussi la touche propre à la liste pour { $other }
keymap-problem-prefix = { $action } : « { $key } » et « { $other_key } » de { $other } commencent de la même façon
keymap-problem-only-f-keys = { $action } n’a que des touches F
keymap-problem-no-unshifted = { $action } n’a aucune touche sans Maj ({ $layouts })

## Search suggestions (ui-model/src/search_hints.rs): what each operator and value finds

search-hint-operator-from = Nom ou adresse de l’expéditeur
search-hint-operator-to = Nom ou adresse du destinataire
search-hint-operator-subject = Mots de l’objet
search-hint-operator-sender = Messages venant exactement de cette adresse
search-hint-operator-domain = Messages venant d’un domaine et de ses sous-domaines
search-hint-operator-has = Messages avec pièces jointes
search-hint-operator-is = Messages non lus, lus, suivis ou d’abonnement
search-hint-operator-before = Envoyés avant un jour donné
search-hint-operator-after = Envoyés à partir d’un jour donné
search-hint-value-attachment = Messages avec pièces jointes
search-hint-value-unread = Messages non lus
search-hint-value-read = Messages lus
search-hint-value-starred = Messages suivis
search-hint-value-subscription = Lettres d’information et autres messages dont vous pouvez vous désabonner
search-hint-after-today = Aujourd’hui
search-hint-after-week = Les 7 derniers jours
search-hint-after-month = Le dernier mois
search-hint-after-year = La dernière année
search-hint-before-today = Avant aujourd’hui
search-hint-before-week = Il y a plus d’une semaine
search-hint-before-month = Il y a plus d’un mois
search-hint-before-year = Il y a plus d’un an
search-hint-day-format = Un jour, par exemple { $example }

## The signature dialog (Signature… on an account)

signature-dialog-title = Signature de { $account }
signature-preview-title = Aperçu
signature-preview-description = Telle qu’elle est envoyée, sur un message clair et sur un message sombre, sous la ligne « -- »
signature-preview-label = Aperçu de la signature
signature-from = De
signature-field-name = Nom
signature-field-title = Fonction
signature-field-company = Entreprise
signature-field-address = Adresse
signature-field-phone = Téléphone
signature-field-email = Adresse e-mail
signature-field-website = Site web
signature-group-you = Vous
signature-group-picture = Image
signature-group-contact = Coordonnées
signature-group-social = Réseaux sociaux
signature-group-social-hint = Adresses web ; chacune s’affiche sous forme de son icône, avec un lien vers elle
signature-picture-title = Photo ou logo
signature-picture-hint = Une photo ou un logo : PNG, JPEG ou GIF, jusqu’à 1 Mo
signature-picture-choose = Choisir…
signature-picture-remove = Retirer
signature-picture-too-large = Cette image dépasse 1 Mo ; choisissez-en une plus petite
signature-picture-not-image = Ce fichier n’est pas au format PNG, JPEG ou GIF ; choisissez-en un autre
signature-picture-unreadable = Impossible de lire ce fichier
signature-picture-filter = PNG, JPEG ou GIF
signature-picture-chooser = Choisir une image
signature-round-title = Photo ronde
signature-round-hint = Pour une photo de vous ; un logo reste tel quel
signature-remove = Supprimer la signature
signature-empty = Remplissez au moins un champ, ou ajoutez une image, pour enregistrer une signature.
signature-saved = Signature enregistrée : les nouveaux messages de { $address } la porteront
signature-save-lost = la signature n’a pas pu être enregistrée
signature-remove-lost = la signature n’a pas pu être supprimée
signature-save-failed = La signature n’a pas pu être enregistrée : { $reason }
signature-removed = Signature supprimée pour { $address } ; ses fichiers restent dans le dossier des signatures
signature-remove-failed = La signature n’a pas pu être supprimée : { $reason }

## Start at Login (the main menu's toggle)

autostart-background-reason = Sealwax continue de synchroniser les messages et de signaler les nouveaux messages quand sa fenêtre est fermée.
autostart-question-title = Lancer Sealwax à l’ouverture de session ?
autostart-flatpak-question =
    Sealwax se lancera sans fenêtre à l’ouverture de session : les messages se synchronisent et les nouveaux messages sont signalés dès le départ. Ouvrez Sealwax comme d’habitude pour voir sa fenêtre.

    Sealwax demande à votre bureau de le lancer à l’ouverture de session, et le bureau peut aussi vous demander votre accord.

    Pour revenir en arrière : désactivez « Lancer Sealwax à l’ouverture de session ».
autostart-unavailable-title = Le lancement à l’ouverture de session n’est pas disponible ici
autostart-unavailable-body = Sealwax fonctionne en Flatpak, qui ne peut se lancer à l’ouverture de session que par le portail Background du bureau, et ce bureau n’en a pas (les portails de Hyprland ne le proposent pas). Sur Omarchy, le paquet propre à Sealwax peut se lancer à l’ouverture de session. Rien n’a été modifié.
autostart-question-installed =
    Sealwax se lancera sans fenêtre à l’ouverture de session : les messages se synchronisent et les nouveaux messages sont signalés dès le départ. Ouvrez Sealwax comme d’habitude pour voir sa fenêtre.

    Sealwax écrit { $path }, qui lance « { $program } { $option } ». Rien d’autre ne change.

    Pour revenir en arrière : désactivez « Lancer Sealwax à l’ouverture de session », ou supprimez ce fichier.
autostart-question-build =
    Sealwax se lancera sans fenêtre à l’ouverture de session : les messages se synchronisent et les nouveaux messages sont signalés dès le départ. Ouvrez Sealwax comme d’habitude pour voir sa fenêtre.

    Sealwax écrit { $path }, qui lance cette version avec { $option }. Rien d’autre ne change.

    Pour revenir en arrière : désactivez « Lancer Sealwax à l’ouverture de session », ou supprimez ce fichier.
autostart-note-development = Ceci est une version de développement : l’entrée la lance depuis son emplacement actuel, et ne fait plus rien une fois qu’elle a disparu.
autostart-note-other = Ce Sealwax n’est pas celui qui est installé : l’entrée le lance depuis son emplacement actuel, et ne fait plus rien une fois qu’il a disparu.
autostart-turned-off = Sealwax ne se lancera pas à l’ouverture de session
autostart-turned-on = Sealwax se lancera à l’ouverture de session
autostart-already-on = Sealwax se lance déjà à l’ouverture de session
autostart-delete-failed = Impossible de supprimer { $path } : { $error }
autostart-write-failed = Impossible d’écrire { $path } : { $error }
autostart-turn-off-failed = Impossible de désactiver le lancement à l’ouverture de session
autostart-turn-on-failed = Impossible d’activer le lancement à l’ouverture de session
autostart-path-unwritable = Le chemin de Sealwax ne peut pas être écrit dans une entrée de démarrage automatique
autostart-desktop-refused = Le bureau n’a pas autorisé Sealwax à se lancer à l’ouverture de session
autostart-desktop-failed = Le bureau n’a pas pu modifier le lancement à l’ouverture de session
autostart-close = Fermer
autostart-start = Lancer à l’ouverture de session

## Make Sealwax the Default Mail App… (the main menu)

default-app-none = aucune application
default-app-gone = { $ours } n’est plus installé
default-app-question-title = Faire de Sealwax l’application de messagerie par défaut ?
default-app-question-undo-command =
    Les liens qui commencent par mailto:, dans votre navigateur et les autres applications, ouvriront un nouveau message dans Sealwax.

    Sealwax définit { $ours } comme gestionnaire de { $mime } pour le bureau, dans { $list } (actuellement : { $now }). Rien d’autre ne change.

    Pour revenir en arrière : { $command }
default-app-question-undo-line =
    Les liens qui commencent par mailto:, dans votre navigateur et les autres applications, ouvriront un nouveau message dans Sealwax.

    Sealwax définit { $ours } comme gestionnaire de { $mime } pour le bureau, dans { $list } (actuellement : { $now }). Rien d’autre ne change.

    Pour revenir en arrière : supprimez la ligne { $mime } sous [Default Applications] dans { $list }
default-app-already-title = Sealwax est déjà l’application de messagerie par défaut
default-app-already-body = Le bureau ouvre les liens mailto: avec { $ours }. Rien n’a été modifié.
default-app-development-title = Une version de développement ne peut pas être l’application de messagerie par défaut
default-app-development-body = Ceci est une version de développement, sans entrée de bureau ({ $ours } n’est pas installé) : le bureau ne pourrait pas la lancer pour un lien mailto:. Installez le paquet de Sealwax et utilisez cette commande dans le Sealwax installé. Rien n’a été modifié.
default-app-missing-title = Sealwax ne peut pas encore être l’application de messagerie par défaut
default-app-missing-body = L’entrée de bureau de Sealwax, { $ours }, n’est pas installée (le paquet de Sealwax l’installe) : le bureau ne pourrait pas lancer Sealwax pour un lien mailto:. Rien n’a été modifié.
default-app-flatpak-title = Choisissez Sealwax dans les paramètres de votre système
default-app-flatpak-body =
    Sealwax fonctionne en Flatpak, qui ne peut pas modifier lui-même les applications par défaut du bureau. Choisissez Sealwax comme application de messagerie dans les paramètres de votre système (GNOME : Paramètres, Applications, Applications par défaut ; KDE : Configuration du système, Applications par défaut), ou lancez ceci dans un terminal :

    { $command }

    Rien n’a été modifié.
default-app-lookup-failed = Impossible de trouver l’application de messagerie par défaut
default-app-make = Définir par défaut
default-app-now = Sealwax est désormais l’application de messagerie par défaut
default-app-failed = Impossible de définir l’application de messagerie par défaut
default-app-close = Fermer
default-app-elsewhere-title = Le bureau ouvre encore les liens mailto: ailleurs
default-app-elsewhere-body = Sealwax a été inscrit dans { $list } comme gestionnaire de { $mime }, mais le bureau indique encore { $still } : une liste propre au bureau (comme ~/.config/hyprland-mimeapps.list) désigne peut-être une autre application en premier.
default-app-failed-title = Sealwax n’a pas pu devenir l’application de messagerie par défaut

## Contact Support and About (the Help menu)

support-heading = Contacter l’assistance
support-body = Écrivez à l’assistance de Sealwax en disant ce qui s’est passé et ce que vous attendiez. Les informations ci-dessous indiquent quel Sealwax vous avez et où il fonctionne, sans rien dire de vos messages ni de vos comptes ; elles aident à trouver la cause. Beaucoup de réponses se trouvent dans le guide d’utilisation.
support-body-no-account = Écrivez à l’assistance de Sealwax depuis votre webmail ou une autre application de messagerie, en disant ce qui s’est passé et ce que vous attendiez. Copiez l’adresse et les informations ci-dessous dans votre message : elles indiquent quel Sealwax vous avez et où il fonctionne, sans rien dire de vos messages. Beaucoup de réponses se trouvent dans le guide d’utilisation.
support-close = Fermer
support-user-guide = Guide d’utilisation
support-write = Écrire à l’assistance
support-copy-address = Copier l’adresse
support-copy-details = Copier les informations
support-copied = Copié
support-address-copied = L’adresse de l’assistance est copiée
support-details-copied = Les informations sont copiées
support-about-comments = Client de messagerie rapide, pensé pour le clavier

## Check for Updates (the Help menu)

updates-checking = Recherche de mises à jour…
updates-asking = Interrogation de GitHub sur la dernière version publiée de Sealwax.
updates-failed-title = Impossible de rechercher des mises à jour
updates-offline = GitHub, où sont publiées les versions de Sealwax, est injoignable. Vérifiez votre connexion à Internet et réessayez.
updates-timeout = GitHub n’a pas répondu à temps. Réessayez plus tard.
updates-certificate = La connexion à GitHub n’a pas pu être vérifiée, sa réponse n’a donc pas été utilisée. Un réseau qui intercepte les connexions sécurisées peut en être la cause.
updates-busy = GitHub limite en ce moment les requêtes venant de votre réseau. Réessayez dans une heure.
updates-no-release = GitHub ne propose aucune version de Sealwax à laquelle comparer la vôtre.
updates-unreadable = La réponse de GitHub n’a pas pu être lue. Réessayez plus tard.
updates-latest-title = Vous avez la dernière version
updates-latest-body = Sealwax { $running } est la version la plus récente.
updates-ahead-body = Ce Sealwax, en version { $running }, est plus récent que la dernière version publiée, { $latest }.
updates-available-title = Sealwax { $latest } est disponible
updates-available-body-key = Vous avez la version { $running }. Pour mettre à jour, copiez cette commande, collez-la dans un terminal et appuyez sur Entrée ; elle demande le mot de passe de votre ordinateur. Appuyez ensuite sur { $key } dans Sealwax et relancez Sealwax. Vos messages, vos comptes et vos réglages restent tels quels.
updates-available-body-menu = Vous avez la version { $running }. Pour mettre à jour, copiez cette commande, collez-la dans un terminal et appuyez sur Entrée ; elle demande le mot de passe de votre ordinateur. Choisissez ensuite Quitter dans le menu de Sealwax et relancez Sealwax. Vos messages, vos comptes et vos réglages restent tels quels.
updates-close = Fermer
updates-copy = Copier la commande
updates-copied = Copié
updates-command-copied = La commande de mise à jour est copiée
updates-now-body = Vous avez la version { $running }. « Mettre à jour maintenant » télécharge la nouvelle version et l’installe ; votre ordinateur demande son mot de passe. Sealwax redémarre ensuite de lui-même. Vos messages, vos comptes et vos réglages restent tels quels.
updates-now = Mettre à jour maintenant
updates-terminal = Mettre plutôt à jour dans un terminal
updates-updating-title = Mise à jour vers Sealwax { $latest }
updates-downloading = Téléchargement de la mise à jour. Vous pouvez fermer cette fenêtre ; la mise à jour continue, et Sealwax redémarre une fois qu’elle est terminée.
updates-downloaded = { $received } sur { $total }
updates-installing = Installation. Saisissez votre mot de passe quand votre ordinateur le demande.
updates-cancel = Annuler la mise à jour
updates-installed-title = Sealwax { $latest } est installé
updates-restarting = Sealwax redémarre maintenant.
updates-restart-ask = Sealwax doit redémarrer pour utiliser la nouvelle version. Les brouillons en cours sont d’abord enregistrés, puis rouverts ; une sauvegarde ou une restauration en cours s’arrête.
updates-restart = Redémarrer maintenant
updates-later = Plus tard
updates-not-installed-title = Sealwax { $latest } n’a pas été installé
updates-try-again = Réessayer
updates-now-unavailable = Ce Sealwax ne peut pas installer lui-même sa mise à jour. Mettez-le plutôt à jour dans un terminal.
updates-now-missing = Cette version publiée n’a aucun fichier que « Mettre à jour maintenant » puisse installer. Mettez plutôt à jour dans un terminal.
updates-now-disk = Le téléchargement n’a pas pu être enregistré sur cet ordinateur. Vérifiez que le disque n’est pas plein, puis réessayez.
updates-now-unverified = La signature du téléchargement ne correspond pas à la clé de publication de Sealwax : rien n’a été installé. Réessayez plus tard ; si cela se reproduit, contactez l’assistance de Sealwax.
updates-now-dismissed = Le mot de passe n’a pas été saisi : rien n’a été installé.
updates-now-not-allowed = Votre ordinateur n’a pas autorisé l’installation. Mettez plutôt à jour dans un terminal.
updates-now-not-newer = Cette version ou une plus récente est déjà installée. Quittez Sealwax et relancez-le pour l’utiliser.
updates-now-busy = Une autre installation ou une mise à jour du système est en cours. Réessayez une fois qu’elle est terminée.
updates-now-failed = pacman n’a pas pu l’installer. Mettez plutôt à jour dans un terminal, qui en affiche la raison.

## Settings files (Preferences…, Customize Shortcuts…): notifications

preferences-unreadable = Impossible de lire { $file } : { $error }
preferences-not-applied = { $file } non appliqué : { $first }{ $others ->
    [0] { "" }
    [one] { " " }(et 1 autre erreur)
   *[other] { " " }(et { $others } autres erreurs)
}
preferences-create-failed = Impossible de créer { $file } : { $error }
preferences-created = { $file } créé avec toutes les valeurs par défaut en commentaire ; Sealwax l’applique quand vous l’enregistrez
preferences-opened = { $file } ouvert ; Sealwax l’applique quand vous l’enregistrez
preferences-open-failed = Impossible d’ouvrir { $path } : { $error }

## GnuPG: Sign Message and Encrypt Message (shown in the composer)

pgp-unavailable-flatpak = Dans le Flatpak, Sealwax n’a pas accès à votre trousseau GnuPG
pgp-unavailable-install = Installez GnuPG pour signer ou chiffrer
pgp-list-failed = GnuPG n’a pas pu lister vos clés
pgp-export-failed = GnuPG n’a pas pu exporter votre clé
pgp-own-key-missing = Votre trousseau GnuPG n’a pas de clé secrète pour { $from }
pgp-own-key-unusable = Votre clé pour { $from } ne peut ni signer ni chiffrer
pgp-own-key-several = Vous avez plusieurs clés pour { $from } : indiquez celle à utiliser dans pgp_key, dans accounts.toml
pgp-not-sent = Non envoyé : { $reason }
pgp-reason-flatpak = dans le Flatpak, Sealwax n’a pas accès à votre trousseau GnuPG
pgp-reason-install = installez GnuPG pour signer ou chiffrer
pgp-reason-missing = aucune clé pour chiffrer à l’intention de { $addresses }. Importez-la dans GnuPG, ou désactivez le chiffrement pour envoyer sans chiffrer
pgp-choose = Choisissez une clé pour { $addresses }
pgp-unverified = Clé non vérifiée : { $addresses }. Vérifiez son empreinte avec le destinataire
pgp-several-keys = Plusieurs clés pour { $addresses } : vous en choisirez une à l’envoi
pgp-no-key-line = Aucune clé de chiffrement pour : { $addresses }

## The account assistant: what it says about a failed sign-in, a failed check and what it found
## (app/src/setup/text.rs)

setup-server-imap = Le serveur de réception (IMAP)
setup-server-smtp = Le serveur d’envoi (SMTP)
setup-server-pop3 = Le serveur de réception (POP3)
setup-this-provider = Ce fournisseur
setup-your-provider = votre fournisseur
setup-the-provider = Le fournisseur

setup-wrong-login-title = Nom d’utilisateur ou mot de passe incorrect
setup-wrong-login-app-password = { $server } ne les a pas acceptés. { $provider } exige ici un mot de passe d’application, pas le mot de passe de votre compte.
setup-wrong-login = { $server } ne les a pas acceptés. Vérifiez-les tous les deux, puis réessayez.
setup-app-password-required-title = Le serveur demande un mot de passe d’application
setup-app-password-required = { $provider } n’accepte les applications de messagerie qu’avec un mot de passe d’application : activez la validation en deux étapes dans votre compte si ce n’est pas déjà fait, puis créez un mot de passe d’application pour Sealwax et saisissez-le ici.
setup-pop3-off-title = POP3 est désactivé pour ce compte
setup-pop3-off = Activez POP3 dans les paramètres web de { $provider }, puis réessayez.
setup-imap-off-title = IMAP est désactivé pour ce compte
setup-imap-off = Activez IMAP dans les paramètres web de { $provider }, puis réessayez.
setup-smtp-off-title = L’envoi est désactivé pour ce compte
setup-smtp-off = { $server } indique que SMTP AUTH, que les applications de messagerie utilisent pour envoyer, est désactivé pour cette boîte aux lettres ou son organisation. Demandez à l’administrateur de votre organisation de l’activer, puis réessayez.
setup-oauth-only-title = Seule une connexion par le navigateur fonctionne ici
setup-oauth-only = { $server } n’accepte pas les mots de passe des applications de messagerie. Sealwax ne propose la connexion par le navigateur que pour les comptes Microsoft.
setup-declined-title = La connexion a été refusée
setup-declined = Microsoft n’a pas laissé entrer Sealwax. Reconnectez-vous et autorisez Sealwax ; pour un compte professionnel, l’administrateur de votre organisation devra peut-être l’autoriser d’abord.
setup-no-tls-title = Aucune connexion sécurisée
setup-no-tls = { $host } ne propose ni TLS ni STARTTLS sur le port { $port }, et Sealwax n’envoie jamais de mot de passe en clair. Vérifiez le serveur, le port et la sécurité ci-dessous.
setup-cert-title = Le certificat du serveur n’est pas reconnu
setup-cert-loopback = { $host } se trouve sur cet ordinateur, et Sealwax ne s’y connecte qu’avec un certificat que vous avez approuvé. Cliquez à nouveau sur « Vérifier les paramètres » pour voir son certificat.
setup-cert = { $host } a présenté un certificat que Sealwax ne peut pas vérifier. Vérifiez le nom du serveur ; s’il est correct, interrogez votre fournisseur sur son certificat.
setup-unreachable-title = Impossible de joindre le serveur
setup-unreachable = Rien ne répond à { $host } sur le port { $port }. Vérifiez le nom du serveur et le port, et que vous êtes en ligne.
setup-timeout-title = Le serveur n’a pas répondu à temps
setup-timeout = { $host } a mis trop de temps à répondre. Vérifiez que vous êtes en ligne, puis réessayez.
setup-no-uidl-title = Ce serveur POP3 ne sait pas suivre les messages
setup-no-uidl = { $server } ne numérote pas ses messages de façon durable (pas de UIDL) : Sealwax téléchargerait tout à nouveau à chaque relève et ne pourrait pas laisser les messages sur le serveur. Utilisez IMAP si votre fournisseur le propose.
setup-busy-title = La boîte aux lettres est occupée
setup-busy = { $server } indique que la boîte aux lettres est en cours d’utilisation ou demande une pause entre deux connexions. Une autre application de messagerie y télécharge peut-être les messages : fermez-la, ou réessayez dans quelques minutes.
setup-refused-title = Le serveur a refusé la connexion
setup-refused-pop3 = { $server } a signalé un problème que Sealwax ne reconnaît pas. Une autre application de messagerie qui télécharge depuis cette boîte aux lettres au même moment peut en être la cause : fermez-la, vérifiez les paramètres ci-dessous, puis réessayez.
setup-refused = { $server } a signalé un problème que Sealwax ne reconnaît pas. Vérifiez les paramètres ci-dessous, ou réessayez plus tard.
setup-not-microsoft-title = Le serveur de ce compte n’appartient pas à Microsoft
setup-not-microsoft = { $server }, enregistré pour ce compte, n’est pas un serveur de Microsoft, et Sealwax ne transmet une connexion Microsoft qu’aux serveurs de Microsoft. Supprimez le compte et ajoutez-le de nouveau : Sealwax utilisera alors les serveurs sur lesquels la connexion est vérifiée.

setup-signin-timeout-title = La connexion n’a pas abouti à temps
setup-signin-timeout = Sealwax a cessé d’attendre le navigateur ou les serveurs de Microsoft. Vérifiez que vous êtes en ligne, puis reconnectez-vous.
setup-signin-not-accepted-title = La connexion n’a pas été acceptée pour la messagerie
setup-signin-not-accepted = { $server } a refusé la connexion. Reconnectez-vous avec le compte Microsoft auquel appartient cette adresse.
setup-signin-refused-title = Le serveur a refusé cette connexion
setup-signin-refused = { $server } n’a pas accepté la connexion venant de Microsoft. Reconnectez-vous ; si cela persiste, le compte n’autorise peut-être pas les applications de messagerie, ce que l’administrateur d’un compte professionnel peut changer.
setup-signin-imap-off = Activez IMAP dans les paramètres de { $provider }, ou demandez à l’administrateur de votre organisation, puis reconnectez-vous.
setup-signin-smtp-off = { $server } indique que Microsoft 365 a désactivé SMTP AUTH, que les applications de messagerie utilisent pour envoyer, pour cette boîte aux lettres ou son organisation. Demandez à l’administrateur de votre organisation de l’activer pour votre boîte aux lettres, puis reconnectez-vous.
setup-signin-unreachable-title = Impossible de joindre Microsoft
setup-signin-unreachable = Les serveurs de Microsoft n’ont pas répondu. Vérifiez que vous êtes en ligne, puis reconnectez-vous.
setup-signin-no-tls = { $server } n’a proposé aucune connexion sécurisée, et Sealwax ne se connecte jamais sans. Vérifiez votre réseau, puis reconnectez-vous.
setup-signin-cert = { $server } a présenté un certificat que Sealwax ne peut pas vérifier. Un réseau qui inspecte les connexions sécurisées peut en être la cause : essayez un autre réseau, puis reconnectez-vous.
setup-signin-failed-title = La connexion n’a pas fonctionné
setup-signin-failed = { $server } a signalé un problème que Sealwax ne reconnaît pas. Reconnectez-vous, ou réessayez plus tard.
setup-signin-keyring-title = Impossible d’enregistrer la connexion
setup-signin-keyring = Le trousseau de clés l’a refusée. Vérifiez qu’un service Secret Service comme gnome-keyring fonctionne, puis reconnectez-vous.

setup-identity-title = Ce n’est pas l’adresse saisie
setup-identity-body = Vous êtes connecté à Microsoft en tant que { $signed_in }, mais vos messages seraient envoyés depuis { $typed }. Microsoft refuse les messages venant d’une adresse depuis laquelle votre compte n’a pas le droit d’envoyer. Ne gardez { $typed } que s’il s’agit d’un alias ou d’une boîte aux lettres partagée depuis laquelle vous pouvez envoyer.
setup-send-from = Envoyer depuis { $address }
setup-keep-address = Garder { $address }

setup-still-waiting = Toujours en attente de Microsoft. Si le navigateur affiche « Approbation de l’administrateur nécessaire », votre organisation doit d’abord autoriser Sealwax : voir le guide d’utilisation.
setup-microsoft-unavailable = La connexion Microsoft n’est pas encore disponible dans cette version de Sealwax.
setup-microsoft-client-id-hint = Il faut un identifiant client Microsoft : renseignez client_id sous [oauth.microsoft] dans config.toml (Préférences l’ouvre). docs/OAUTH-SETUP.md explique comment en enregistrer un.
setup-pop3-note = Sealwax télécharge les nouveaux messages dans des dossiers sur cet ordinateur et les laisse sur le serveur. Pour les y supprimer au bout de quelques jours, renseignez delete_after_days dans accounts.toml.

setup-signed-in-again = { $name } est de nouveau connecté
setup-password-accepted = Mot de passe accepté pour { $name }

setup-wrong-password-title = Mot de passe incorrect
setup-wrong-password-app-password = { $server } ne l’a pas accepté. { $provider } exige ici un mot de passe d’application, pas le mot de passe de votre compte.
setup-wrong-password = { $server } ne l’a pas accepté. Vérifiez-le et réessayez ; si vous l’avez changé chez votre fournisseur, saisissez le nouveau.
setup-oauth-only-again = { $server } n’accepte plus les mots de passe des applications de messagerie. Sealwax ne propose la connexion par le navigateur que pour les comptes Microsoft.
setup-again-no-tls = { $host } n’a proposé aucune connexion sécurisée sur le port { $port }, et Sealwax n’envoie jamais de mot de passe sans. Vérifiez votre réseau, puis réessayez.
setup-again-cert = { $host } a présenté un certificat que Sealwax ne peut pas vérifier. Un réseau qui inspecte les connexions sécurisées peut en être la cause : essayez un autre réseau, puis réessayez.
setup-again-unreachable = Rien ne répond à { $host } sur le port { $port }. Vérifiez que vous êtes en ligne, puis réessayez.
setup-password-not-saved-title = Le mot de passe n’a pas été enregistré
setup-password-not-saved = { $server } ou le trousseau de clés a signalé un problème que Sealwax ne reconnaît pas. Réessayez maintenant ou plus tard.

setup-unsupported-title = { $provider } ne fonctionne pas avec les applications de messagerie
setup-unsupported = { $provider } ne propose pas IMAP : aucune application de messagerie ne peut s’y connecter. Utilisez l’application de { $provider } pour cette adresse.
setup-no-mail-title = { $domain } ne reçoit pas de messages
setup-no-mail = Le domaine indique qu’il ne reçoit pas de messages. Vérifiez que l’adresse ne contient pas de faute de frappe.
setup-not-found-title = Aucun paramètre trouvé pour { $domain }
setup-not-found = Recopiez-les depuis les pages d’aide de votre fournisseur.
setup-no-engine-title = Non connecté au moteur de messagerie
setup-no-engine = Cette version de Sealwax n’a pas encore de moteur de messagerie : elle ne peut ni rechercher ni vérifier un compte.
setup-keyring-title = Impossible d’enregistrer le mot de passe
setup-keyring = Le trousseau de clés l’a refusé. Vérifiez qu’un service Secret Service comme gnome-keyring fonctionne, puis réessayez.
setup-save-failed-title = Impossible d’enregistrer le compte
setup-settings-file = Sealwax n’a pas pu écrire accounts.toml. Vérifiez que son dossier de réglages est accessible en écriture, puis réessayez.
setup-store = Une erreur est survenue dans la base de messages. Réessayez ; si cela persiste, le journal donne les détails.
setup-save-missing = Un problème est survenu en cours de route. Réessayez.
setup-exists-title = Ce compte est déjà configuré
setup-exists = Un compte avec cette adresse existe déjà dans Sealwax.
setup-expired-title = La connexion a expiré
setup-expired = Reconnectez-vous avec Microsoft, puis ajoutez le compte.

setup-source-preset = Fournisseurs intégrés
setup-source-autoconfig = Configuration automatique de { $domain }
setup-source-ispdb = Liste des fournisseurs de Mozilla
setup-source-mx = DNS (MX)
setup-source-srv = DNS (SRV)
setup-source-probe = Noms de serveur courants
setup-username-address = Nom d’utilisateur : votre adresse complète
setup-username-local-part = Nom d’utilisateur : la partie avant le @
setup-username-other = Nom d’utilisateur : celui que votre fournisseur vous a donné
setup-confirm-note-provider = Trouvé par { $provider }, qui gère les messages de ce domaine. Vérifiez le nom d’utilisateur avant de vous connecter.
setup-confirm-note = Trouvé par l’hébergeur de messagerie du domaine. Vérifiez le nom d’utilisateur avant de vous connecter.
setup-app-password-hint = { $provider } exige un mot de passe d’application, pas le mot de passe de votre compte.
setup-bridge-password = Mot de passe de Bridge
setup-bridge-hint = Lancez { $provider } Bridge sur cet ordinateur, puis saisissez le mot de passe qu’il affiche pour cette adresse, pas votre mot de passe { $provider }.
setup-enable-imap-hint = Activez d’abord IMAP dans les paramètres de { $provider }.
setup-certificate-title = Approuver le certificat de ce serveur ?
setup-trust = Approuver et se connecter
setup-dont-trust = Ne pas approuver
setup-certificate-imap = Le serveur de réception (IMAP) { $host }, port { $port }, fonctionne sur cet ordinateur, et votre système ne reconnaît pas son certificat. Des programmes comme Proton Mail Bridge créent le leur. Approuvez-le si vous en utilisez un ici : Sealwax acceptera ce certificat de ce serveur, et d’aucun autre.
setup-certificate-pop3 = Le serveur de réception (POP3) { $host }, port { $port }, fonctionne sur cet ordinateur, et votre système ne reconnaît pas son certificat. Des programmes comme Proton Mail Bridge créent le leur. Approuvez-le si vous en utilisez un ici : Sealwax acceptera ce certificat de ce serveur, et d’aucun autre.
setup-certificate-smtp = Le serveur d’envoi (SMTP) { $host }, port { $port }, fonctionne sur cet ordinateur, et votre système ne reconnaît pas son certificat. Des programmes comme Proton Mail Bridge créent le leur. Approuvez-le si vous en utilisez un ici : Sealwax acceptera ce certificat de ce serveur, et d’aucun autre.

## The account assistant's screens (app/src/setup/view.rs)

setup-checking = Vérification
setup-state-checking = vérification…
setup-state-found = trouvé
setup-state-no-match = aucun résultat
setup-state-not-used = non utilisé
setup-state-checked = vérifié
setup-check-passed = réussie
setup-check-next = suivante
setup-server-check = Vérification du serveur
setup-imap-server = Serveur IMAP
setup-smtp-server = Serveur SMTP
setup-pop3-server = Serveur POP3
setup-imap-port = Port IMAP
setup-imap-security = Sécurité IMAP
setup-smtp-port = Port SMTP
setup-smtp-security = Sécurité SMTP
setup-pop3-port = Port POP3
setup-pop3-security = Sécurité POP3
setup-port = Port
setup-security = Sécurité
setup-incoming-mail = Réception
setup-help = Demander de l’aide à l’assistance de Sealwax
setup-label-placeholder = Affiché dans la barre latérale
setup-name-placeholder = Affiché aux personnes à qui vous écrivez
setup-caption = Ajouter un compte
setup-caption-again = Se reconnecter
setup-email-address = Adresse e-mail
setup-your-name = Votre nom
setup-account-name = Nom du compte
setup-colour = Couleur
setup-microsoft-title = Se connecter avec Microsoft
setup-microsoft-button = Se connecter avec Microsoft
setup-microsoft-note = Votre navigateur ouvre la page de connexion de Microsoft. Sealwax ne voit jamais votre mot de passe ; il garde un jeton de connexion dans votre trousseau de clés.
setup-waiting = En attente
setup-waiting-label = En attente du navigateur…
setup-open-again = Rouvrir la page de connexion
setup-microsoft-footnote = Outlook.com et Microsoft 365 n’acceptent que la connexion Microsoft pour les applications de messagerie.
setup-microsoft-unavailable-tooltip = Pas encore disponible dans cette version
setup-fingerprint = Empreinte SHA-256
setup-username = Nom d’utilisateur
setup-password = Mot de passe
setup-app-password = Mot de passe d’application
setup-manual-caption = Configuration manuelle
setup-manual-link = Configurer manuellement
setup-restore-link = Restaurer une sauvegarde…
setup-back = Précédent
setup-next = Suivant
setup-sign-in = Se connecter
setup-check-settings = Vérifier les paramètres
setup-close = Annuler (Échap)
setup-heading-address = Saisissez votre adresse
setup-looking-up = Recherche de votre fournisseur…
setup-checking-login = Vérification de vos identifiants auprès du serveur…
setup-saving = Enregistrement du compte…
setup-finds-settings = Sealwax trouve pour vous les paramètres du serveur.
setup-signin-again-note = Sealwax garde vos messages ; rien ne se synchronise tant que vous ne vous êtes pas reconnecté.
setup-microsoft-account = Compte { $provider }
setup-password-again-note = Le serveur n’accepte plus le mot de passe enregistré dans Sealwax. Saisissez-le à nouveau ; rien ne se synchronise d’ici là.
setup-blocked-title = Impossible d’ajouter cette adresse
setup-identity-heading = Vérifiez l’adresse d’envoi
setup-certificate-heading = Un serveur sur cet ordinateur
setup-manual-note = Recopiez les paramètres depuis les pages d’aide de votre fournisseur.
setup-failed-title = Impossible de se connecter

## What to fix in a field of the account assistant (app/src/setup/form.rs)

setup-not-sendable = Sealwax ne peut pas encore envoyer depuis cette adresse : avant le @, elle ne peut contenir que des lettres sans accent, des chiffres et des symboles comme . _ + -
setup-invalid-address = Une adresse e-mail s’écrit comme nom@example.test.
setup-invalid-pop3-host = Le serveur POP3 est un nom comme pop.example.test, fait de lettres, de chiffres, de points et de tirets, ou une adresse IP.
setup-invalid-imap-host = Le serveur IMAP est un nom comme imap.example.test, fait de lettres, de chiffres, de points et de tirets, ou une adresse IP.
setup-invalid-smtp-host = Le serveur SMTP est un nom comme smtp.example.test, fait de lettres, de chiffres, de points et de tirets, ou une adresse IP.
setup-invalid-pop3-port = Le port POP3 est un nombre de 1 à 65535.
setup-invalid-imap-port = Le port IMAP est un nombre de 1 à 65535.
setup-invalid-smtp-port = Le port SMTP est un nombre de 1 à 65535.
setup-invalid-username = Saisissez le nom d’utilisateur.
setup-invalid-password = Saisissez le mot de passe.

## Account colours: the names of the swatches (their tooltips and names for screen readers)

setup-color-none = Aucune couleur
setup-color-rose = Rose
setup-color-clay = Argile
setup-color-olive = Olive
setup-color-sage = Sauge
setup-color-teal = Sarcelle
setup-color-slate = Ardoise
setup-color-iris = Iris
setup-color-mauve = Mauve

## Edit Account… (app/src/setup/edit.rs)

setup-edit-account-title = Modifier { $account }
setup-edit-account-title-many = Modifier un compte
setup-edit-account-body = Sealwax affiche le compte sous ce nom et cette couleur dans la barre latérale. Le nom que les destinataires voient sur vos messages ne change pas.
setup-edit-account-choice = Compte
setup-edit-account-first-sync = Messages à synchroniser
setup-edit-account-first-sync-recent = Les 90 derniers jours
setup-edit-account-first-sync-year = Les 12 derniers mois
setup-edit-account-first-sync-all = Tout
setup-edit-account-saved = { $title } enregistré
setup-edit-account-save-failed = Impossible d’enregistrer { $title } : { $error }

## Remove Account… (app/src/setup/remove.rs)

setup-remove-account-title = Supprimer { $account } ?
setup-remove-account-title-many = Supprimer un compte ?
setup-remove-account-button = Supprimer
setup-remove-account-choice = Compte à supprimer
setup-remove-account-body = Sealwax supprime les messages du compte stockés sur cet ordinateur, son mot de passe dans le trousseau de clés et son entrée dans accounts.toml. Les messages sur le serveur restent.
setup-remove-account-body-pop3 = Sealwax supprime les messages du compte stockés sur cet ordinateur, son mot de passe dans le trousseau de clés et son entrée dans accounts.toml. Les dossiers de ce compte POP3 n’existent que sur cet ordinateur : ses messages envoyés, ses brouillons et les messages que le serveur n’a plus seront définitivement perdus.
setup-remove-account-removed = { $address } supprimé
setup-remove-account-failed = Impossible de supprimer { $address } : { $error }
setup-account-why-keyring = le trousseau de clés a refusé le secret
setup-account-why-settings-file = accounts.toml n’a pas pu être écrit
setup-account-why-store = erreur de la base de messages
setup-account-why-exists = un compte avec cette adresse existe déjà
setup-account-why-missing = ce compte n’existe pas
setup-account-why-sign-in-expired = la connexion a expiré

## The account assistant: the notification when it is done

setup-added = { $address } ajouté


## Export Backup… (backup.rs): one encrypted file with the mail and settings on this computer

backup-title = Exporter une sauvegarde
backup-body = Crée un seul fichier chiffré avec les messages, les brouillons, les comptes, les règles et les réglages que Sealwax a sur cet ordinateur. Les mots de passe et les connexions n’y figurent pas.
backup-passphrase = Phrase secrète
backup-passphrase-again = Confirmer la phrase secrète
backup-hint = Au moins { $count } caractères ; quelques mots sans rapport entre eux font l’affaire. Sans la phrase secrète, personne ne peut ouvrir la sauvegarde, et Sealwax ne peut pas la retrouver.
backup-too-short = { $count ->
    [one] Il manque encore { $count } caractère.
   *[other] Il manque encore { $count } caractères.
}
backup-differs = Les deux phrases secrètes ne sont pas encore identiques.
backup-ready = Conservez la phrase secrète en lieu sûr. Sealwax ne peut pas la retrouver.
backup-size = Le fichier fera environ { $size }.
backup-choose = Choisir l’emplacement…
backup-chooser = Enregistrer la sauvegarde
backup-not-local = Sealwax ne peut pas écrire à cet endroit. Choisissez un dossier sur cet ordinateur ou sur un disque qui y est branché.
backup-running = Sauvegarde en cours
backup-copying = Copie de la base de messages…
backup-writing = { $percent } % sur { $size }
backup-finishing = En attente du disque…
backup-stopping = Arrêt…
backup-running-body = Vous pouvez fermer cette fenêtre et continuer à utiliser Sealwax. « Exporter une sauvegarde… » la rouvre.
backup-progress = Progression de la sauvegarde
backup-stop = Arrêter la sauvegarde
backup-close = Fermer
backup-done = Sauvegarde terminée
backup-done-body = « { $name } » fait { $size } et contient { $messages }.
backup-messages = { $count ->
    [one] { $formatted } message
   *[other] { $formatted } messages
}
backup-missing = { $count ->
    [one] Le contenu de { $count } message ou pièce jointe était déjà absent ou endommagé sur cet ordinateur.
   *[other] Le contenu de { $count } messages ou pièces jointes était déjà absent ou endommagé sur cet ordinateur.
}
backup-skipped = { $count ->
    [one] { $count } fichier du dossier des signatures a été laissé de côté : Sealwax ne peut pas l’utiliser.
   *[other] { $count } fichiers du dossier des signatures ont été laissés de côté : Sealwax ne peut pas les utiliser.
}
backup-failed = La sauvegarde n’a pas été créée
backup-again = Réessayer
backup-why-busy = Une autre sauvegarde est en cours. Attendez qu’elle soit terminée.
backup-why-no-space = Il n’y a pas assez d’espace libre à cet endroit : la sauvegarde a besoin d’environ { $size }.
backup-why-no-space-here = Il n’y a pas assez d’espace libre sur le disque où Sealwax garde ses messages : la création d’une sauvegarde y demande temporairement environ { $size }.
backup-why-too-large = Ce disque ne peut pas contenir un fichier aussi gros. FAT32, qu’utilisent beaucoup de clés USB, s’arrête à 4 Go ; choisissez un autre disque.
backup-why-settings = { $file } ne peut pas être lu : la sauvegarde serait incomplète. Vérifiez le fichier et réessayez.
backup-why-folder = Le dossier « { $folder } » de Sealwax ne peut pas être lu : la sauvegarde serait incomplète. Vérifiez le dossier et réessayez.
backup-why-accounts = accounts.toml contient une erreur ({ $mistake }). Une sauvegarde qui la contient ne pourrait pas être restaurée. Corrigez accounts.toml et réessayez.
backup-why-store = La base de messages de Sealwax n’a pas pu être copiée.
backup-why-in-the-way = Un fichier nommé « { $name }.part » existe déjà à cet endroit. Déplacez-le, ou choisissez un autre nom.
backup-why-not-allowed = Sealwax n’a pas le droit d’écrire à cet endroit. Choisissez un autre dossier.
backup-why-target = Le fichier n’a pas pu être écrit. Le disque est peut-être plein, retiré ou protégé en écriture.
backup-why-lost = La sauvegarde s’est arrêtée de façon inattendue.
backup-show = Afficher
backup-quit-title = Arrêter la sauvegarde et quitter ?
backup-quit-body = La sauvegarde n’est pas terminée. Si elle devait en remplacer une plus ancienne, celle-ci reste telle quelle.
backup-quit-stay = Continuer
backup-quit-stop = Arrêter et quitter

## Restore from a Backup… (restore/): a file made with Export Backup… read, shown and put in place

restore-title = Restaurer une sauvegarde
restore-body = Place dans ce Sealwax les messages, les brouillons, les comptes, les règles et les réglages d’une sauvegarde. Vous voyez son contenu avant toute modification.
restore-file = Fichier de sauvegarde
restore-no-file = Aucun fichier choisi
restore-choose = Choisir un fichier…
restore-chooser = Choisir une sauvegarde
restore-filter = Sauvegardes Sealwax
restore-filter-all = Tous les fichiers
restore-open = Ouvrir la sauvegarde
restore-hint-file = Choisissez un fichier créé avec « Exporter une sauvegarde… », comme sealwax-2026-12-15.tar.age.
restore-hint-passphrase = Saisissez la phrase secrète avec laquelle la sauvegarde a été créée.
restore-hint-ready = Le fichier entier est d’abord vérifié.
restore-wrong-passphrase = Cette phrase secrète n’ouvre pas cette sauvegarde. Vérifiez les majuscules, les espaces et la disposition de votre clavier, puis réessayez.
restore-not-local = Sealwax ne peut pas lire de fichiers à cet endroit. Copiez la sauvegarde sur cet ordinateur ou sur un disque qui y est branché, puis choisissez cette copie.
restore-reading-title = Lecture de la sauvegarde
restore-opening = Ouverture de la sauvegarde…
restore-reading = { $percent } % sur { $size }
restore-checking = Vérification des messages…
restore-reading-body = Rien n’a encore été modifié sur cet ordinateur.
restore-progress = Progression
restore-stop = Arrêter
restore-review-title = Contenu de la sauvegarde
restore-made = Créée le { $date } à { $clock } avec Sealwax { $version }.
restore-made-unknown = Créée avec Sealwax { $version }.
restore-amount = Elle contient { $messages }, { $size } au total.
restore-accounts = Comptes
restore-accounts-body = Vérifiez que ce sont bien vos serveurs de messagerie. Ils recevront vos mots de passe quand vous les saisirez à nouveau.
restore-account-in = Réception : { $server }
restore-account-out = Envoi : { $server }
restore-commands = Commandes « Ouvrir avec »
restore-commands-body = Les réglages de la sauvegarde contiennent des commandes qui lancent des programmes sur cet ordinateur. Elles sont désactivées, sauf si vous les gardez. Ne les gardez que si vous les connaissez.
restore-keep-commands = Garder ces commandes
restore-unusable = { $file } contient une erreur{ $mistake }. Il est restauré tel quel, et ne s’applique pas tant que vous ne l’avez pas corrigé.
restore-mistake = {" "}({ $error })
restore-missing = { $count ->
    [one] Le contenu de { $count } message ou pièce jointe n’est pas dans la sauvegarde. Sealwax le télécharge à nouveau si le serveur l’a encore.
   *[other] Le contenu de { $count } messages ou pièces jointes n’est pas dans la sauvegarde. Sealwax les télécharge à nouveau si le serveur les a encore.
}
restore-held = { $count ->
    [one] { $count } message attendait d’être envoyé. L’autre ordinateur l’a peut-être envoyé depuis : Sealwax vous demandera donc votre accord avant de l’envoyer.
   *[other] { $count } messages attendaient d’être envoyés. L’autre ordinateur les a peut-être envoyés depuis : Sealwax vous demandera donc votre accord pour chacun avant de l’envoyer.
}
restore-back-to-drafts = { $count ->
    [one] { $count } message qui attendait d’être envoyé retourne dans vos brouillons.
   *[other] { $count } messages qui attendaient d’être envoyés retournent dans vos brouillons.
}
restore-pop3 = { $account } supprime les messages de son serveur POP3. Si vous continuez à l’utiliser aussi sur l’autre ordinateur, chaque ordinateur ne recevra qu’une partie des messages.
restore-passwords = Les mots de passe et les connexions ne figurent pas dans une sauvegarde : chaque compte vous redemandera le sien.
restore-copy = Cette opération copie Sealwax sur cet ordinateur. Elle ne synchronise pas ensuite les deux ordinateurs.
restore-restarts = Sealwax redémarre quand vous appuyez sur Restaurer.
restore-restore = Restaurer
restore-placing-title = Restauration
restore-placing = Préparation du redémarrage de Sealwax…
restore-done = Sauvegarde restaurée. Chaque compte vous redemande son mot de passe.
restore-failed = La sauvegarde n’a pas été restaurée
restore-why-busy = Une autre sauvegarde est en cours de création ou de lecture. Attendez qu’elle soit terminée.
restore-why-full = Il n’y a pas assez d’espace libre sur le disque où Sealwax garde ses messages.
restore-why-no-space = Il n’y a pas assez d’espace libre sur le disque où Sealwax garde ses messages : la sauvegarde y a besoin d’environ { $size }.
restore-why-not-a-backup = Ce fichier n’est pas une sauvegarde Sealwax.
restore-why-newer = Cette sauvegarde a été créée par une version plus récente de Sealwax. Mettez d’abord Sealwax à jour.
restore-why-damaged = La sauvegarde est endommagée ou incomplète : rien n’en a été tiré. Si vous avez une autre copie du fichier, essayez celle-ci.
restore-why-unreadable = Le fichier n’a pas pu être lu. Le disque a peut-être disparu, ou Sealwax n’a pas le droit de le lire.
restore-why-accounts = La liste des comptes de la sauvegarde ne peut pas être lue{ $mistake }. La sauvegarde a été créée par Sealwax { $theirs }, et vous utilisez Sealwax { $ours } ; si la première version est plus récente, mettez d’abord Sealwax à jour.
restore-why-store = La sauvegarde n’a pas pu être décompressée dans le dossier où Sealwax garde ses messages.
restore-why-not-empty = Ce Sealwax a déjà un compte, ou une erreur dans son accounts.toml. Une sauvegarde ne peut être restaurée que s’il n’y a aucun compte.
restore-why-settings = Sealwax n’a pas pu écrire ses réglages. Le disque est peut-être plein ou protégé en écriture. Rien n’a été modifié.
restore-why-lost = La lecture de la sauvegarde s’est arrêtée de façon inattendue. Rien n’a été modifié.

restore-blocked-title = La restauration n’est pas terminée
restore-blocked-busy = Un autre Sealwax est encore ouvert. Fermez-le, puis réessayez.
restore-blocked-failed = Sealwax n’a pas pu mettre en place les messages et les réglages restaurés. Il s’ouvrira une fois que ce sera fait. Rien n’est perdu : vérifiez que le disque n’est ni plein ni protégé en écriture, puis réessayez.
restore-blocked-reason = Raison indiquée : { $error }
restore-blocked-again = Réessayer
restore-blocked-quit = Quitter
restore-given-up = Sealwax a désormais un compte sur cet ordinateur, ou une partie de ce qui avait été préparé a disparu. Vos messages et vos réglages sont tels qu’ils étaient. Tant qu’il n’y a aucun compte, vous pouvez restaurer à nouveau la sauvegarde.
restore-open-sealwax = Ouvrir Sealwax

