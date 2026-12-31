
# machine translated (French), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = Installer { $name }

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Bienvenue

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Disque

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Confidentialité

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Mot de passe

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Compte

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Prêt

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Installation

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Terminé

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Préparation

# Red line at the foot when the installer's helper could not be started.
installer-no-start = Impossible de démarrer l'installateur : { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = Impossible de lire le plan.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = Impossible de lire le plan : { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = L'installation s'est arrêtée. Rien de plus n'a été écrit.

# Name of the round button at the foot that goes back a page.
installer-back = Retour

# Name of the main button at the foot that goes to the next page.
installer-next = Suivant

# SAFETY: needs a human review before it ships
# Name of the main button at the foot of the Ready page that starts the install.
installer-install = Installer

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = Redémarrer maintenant

# Beside the keyboard test box on the first page.
installer-try-keyboard = Essayer le clavier

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Saisir pour essayer le clavier

# SAFETY: needs a human review before it ships
# Note beside Install after one press, when the second press writes beside another system.
installer-arm = Cliquez à nouveau pour installer

# SAFETY: needs a human review before it ships
# Note beside Install after one press, when the second press erases a whole disk.
installer-arm-erase = Cliquez à nouveau pour effacer et installer

# Note beside Next on the first page while no language is chosen.
installer-missing-language = Choisir une langue
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Choisissez la langue de Trindle

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Choisissez un clavier

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Choisir le fuseau

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Choisir un disque

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Nouvelle lecture des disques

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Saisir deux fois le même mot de passe du disque

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Saisissez un identifiant de connexion

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Saisir un nom d'ordinateur

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Saisir deux fois le mot de passe

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Choisir anneau ou barre

installer-flatpak-no-browser = Aucun navigateur web ne sera installé

# Title of the first page.
installer-welcome-title = Bienvenue dans { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Langue
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Langue de Trindle

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Clavier

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Fuseau horaire

# Under a card's head while nothing has been chosen in its list.
installer-select = Sélectionner

# Title of the disk page.
installer-disks-title = Disque pour { $name }

# Sentence under the title of the disk page.
installer-disks-help = Remplace tout le contenu du disque choisi, sauf si l'installation à côté de l'existant est choisie.

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle n'a pas trouvé de disque assez grand. Il lui faut 20 Go.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = Effacer tout le disque

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Partager le disque avec { $what }

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } conservés pour l'existant, { $mine } pour Trindle

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = Espace vide

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } et { $last }

# Under a disk's name: what is on it.
installer-disk-has = Contient { $list }

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = Contient { $list }, chiffré

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = Contient un système chiffré

# Under a disk's name: there is nothing on it.
installer-disk-empty = Vide

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = Contient des fichiers, mais aucun système que Trindle reconnaît

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = Fichier d'échange, { $gb } Go

# Name of the switch that makes a swap file.
installer-swap-switch = Créer un fichier d'échange

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Installer Flatpak

# The two answers to that card's question.
installer-flatpak-yes = Oui
installer-flatpak-no = Non

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question } : { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Le démarrage sécurisé (Secure Boot) est activé, donc la veille prolongée est impossible, mais un fichier d'échange aide quand la mémoire manque. Il n'est créé que si le disque a largement la place.

# Title of the page about encrypting the disk.
installer-privacy-title = Chiffrement du disque

# Head of the card with the three choices.
installer-privacy-locked = Verrouillage du disque

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = Ne pas chiffrer

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Chiffrer, mot de passe au démarrage

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Chiffrer, déverrouiller avec la puce TPM

# Head of the card about the TPM chip.
installer-privacy-about = Puce TPM

# In the card about the chip, on a computer that has one.
installer-privacy-chip = L'ordinateur a une puce TPM. Le premier démarrage après l'installation demande une fois le mot de passe, le temps de configurer la puce. Ensuite, la puce déverrouille le disque. Garder le mot de passe : il sera nécessaire si la puce est remplacée ou si le disque est déplacé vers un autre ordinateur.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = L'ordinateur n'a aucune puce TPM que Trindle puisse utiliser, donc le mot de passe est demandé à chaque démarrage.

# Title of the disk password page.
installer-disk-title = Mot de passe du disque

# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = Mot de passe du disque

# Name of the round button that makes up a passphrase.
installer-disk-suggest = Suggérer une phrase secrète

# Label and name of the second box of a password, where it is typed again.
installer-same-again = Répéter le mot de passe

# Red line under the password boxes when the two do not match.
installer-mismatch = Les deux mots de passe ne correspondent pas.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = Copie papier

# Words in that card.
installer-disk-write-down-text = Noter le mot de passe sur papier et le garder en lieu sûr, loin de l'ordinateur. Sans lui, personne ne pourra jamais ouvrir le disque. Il n'existe aucun autre moyen d'y accéder. Une phrase secrète de quatre mots ordinaires est facile à saisir et difficile à deviner.

# Title of the account page.
installer-you-title = Compte utilisateur

# Head of the card with the name boxes.
installer-account = Noms

# Label and name of the box for the person's name.
installer-your-name = Nom complet

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = Jean Dupont
installer-user-name-example = jean
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = Identifiant de connexion

# Label and name of the box for the computer's name.
installer-host-name = Nom de l'ordinateur

# Head of the card with the password boxes.
installer-your-password = Mot de passe

# Label and name of the first password box.
installer-password = Mot de passe

# Label of the strength meter and the name a screen reader gives it.
installer-strength = Robustesse du mot de passe

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Saisissez un identifiant de connexion.

# Red line under the account boxes: a name is too long.
installer-name-too-long = Ce nom est trop long.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = Commencez par une lettre a-z.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Utilisez seulement a-z, 0-9, - et _.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = Le système utilise déjà ce nom.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Donner un nom à l'ordinateur.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Utilisez seulement des lettres, des chiffres et -.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Deviné immédiatement.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] Deviné en { $n } minute environ.
       *[other] Deviné en { $n } minutes environ.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] Deviné en { $n } heure environ.
       *[other] Deviné en { $n } heures environ.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] Deviné en { $n } jour environ.
       *[other] Deviné en { $n } jours environ.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] Il faudrait { $n } an environ pour le deviner.
       *[other] Il faudrait { $n } ans environ pour le deviner.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = Il faudrait plus de temps que toute l'histoire connue pour le deviner.

# Title of the Ready page.
installer-ready-title = Prêt à installer

# Head of the card about security updates.
installer-ready-security = Mises à jour de sécurité

# In the card about security updates.
installer-ready-security-text = { $name } installe chaque jour les correctifs de sécurité de Debian. Désactivation dans Réglages, À propos de l'ordinateur.
installer-ready-notice = Logiciel libre et open source sous GNU GPL version 3, sans garantie.

# SAFETY: needs a human review before it ships
# Sentence under the title when a whole disk will be replaced.
installer-ready-replaced = Tout ce qui se trouve sur { $disk } sera remplacé.

# SAFETY: needs a human review before it ships
# Sentence under the title when the install goes beside what is there.
installer-ready-kept = Tout ce qui se trouve sur { $part } est conservé, mais faites d'abord une sauvegarde. Une coupure de courant pendant la réduction peut faire perdre des fichiers.

# Sentence under the title when no disk has been chosen.
installer-ready-none = Aucun disque choisi

# SAFETY: needs a human review before it ships
# Name of a row in the list: the whole disk will be used.
installer-ready-whole = Tout { $disk }

# SAFETY: needs a human review before it ships
# Words of that row.
installer-ready-whole-text = Tout ce qu'il contient est remplacé par { $name }.

# SAFETY: needs a human review before it ships
# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = À côté de { $part }

# Words of that row.
installer-ready-beside-text = { $part } est réduite à { $size }, et { $name } s'installe dans l'espace libéré.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = Aucun disque

# Words of that row.
installer-ready-no-disk-text = Choisissez un disque.

# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = Non chiffré

# Words of that row.
installer-ready-plain-text = Quiconque retire le disque peut le lire.

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = Chiffré

# Words of that row when a password is typed at each start.
installer-ready-locked-password = Le mot de passe est saisi à chaque démarrage.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = Le mot de passe est saisi une fois, puis la puce TPM déverrouille le disque.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Plus un fichier d'échange de { $gb } Go.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Nécessite une puce TPM que Trindle peut utiliser.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = L'ordinateur a une puce TPM, qui peut déverrouiller un disque chiffré.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = L'ordinateur n'a aucune puce TPM que Trindle puisse utiliser.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle en { $trindle }, clavier { $keyboard }, heure { $zone }.

# Title of the page shown while the install runs.
installer-installing-title = Installation de { $name }

# Head of the card that holds the short tour.
installer-tour = Une courte visite

# Title of the last page.
installer-done-title = { $name } installé

# Head of the card that repeats the warning about the disk password.
installer-done-keep = Mot de passe du disque

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = Le disque est chiffré. Le premier démarrage demande une fois le mot de passe du disque, le temps de configurer la puce, puis le disque s'ouvre tout seul. Noter le mot de passe sur papier et le garder en lieu sûr, loin de l'ordinateur. Sans lui, personne ne pourra jamais ouvrir le disque.

# In that card when the password is typed at each start.
installer-keep-password = Le disque est chiffré. Si ce n'est pas déjà fait, noter le mot de passe du disque sur papier et le garder en lieu sûr, loin de l'ordinateur. Sans lui, personne ne pourra jamais ouvrir le disque.

# Title of the first slide.
installer-slide-ring = Tout dans un seul cercle
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Tout dans un seul menu

# Words of the first slide.
installer-slide-ring-text = Déplacer le pointeur au bord de l'écran et cliquer pour ouvrir l'anneau. Les programmes sont tout autour, l'heure et les interrupteurs au milieu.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Appuyer sur le bouton à l'extrémité gauche de la barre, ou sur la touche Super, pour ouvrir le menu. Les programmes sont dans le menu, avec les curseurs de son et de luminosité et les interrupteurs à côté.

# Title of the second slide.
installer-slide-snapshots = Annuler une mauvaise mise à jour

# Words of the second slide.
installer-slide-snapshots-text = Trindle prend un instantané du système avant et après chaque changement de logiciel. Remettre le système dans l'un d'eux depuis Réglages, ou depuis le menu de démarrage si l'ordinateur ne démarre plus.

# Title of the third slide.
installer-slide-apps = Des applications qui ne gênent pas

# Words of the third slide.
installer-slide-apps-text = Applications Flathub, applications de Debian, AppImages et sources de logiciels au même endroit, avec des sauvegardes transportables sur un autre ordinateur.

# Title of the fourth slide.
installer-slide-yours = Personnaliser

# Words of the fourth slide.
installer-slide-yours-text = Choisir le thème clair ou sombre, des sons, et utiliser un presse-papiers qui garde en mémoire ce qui a été copié.

# Title of the fifth slide.
installer-slide-small = Petit et silencieux

# Words of the fifth slide.
installer-slide-small-text = Le bureau consomme peu de mémoire et démarre en quelques secondes : un vieil ordinateur portable paraît neuf.

# Title of the tour slide about the ring.
installer-tour-ring = L'anneau, c'est tout le bureau

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Cliquer au bord de l'écran pour ouvrir l'anneau

# Note on the ring picture, at the time.
installer-tour-ring-time = L'heure et la date sont au milieu

# Note on the ring picture, at the programs.
installer-tour-ring-programs = Les programmes sont tout autour

# Note on the ring picture, at the switches.
installer-tour-ring-switches = Interrupteurs pour le son, l'écran, toutes les applications, le maintien éveillé et l'extinction

# Title of the tour slide about Settings.
installer-tour-settings = Les paramètres, en mots simples

# Note on the Settings picture, at Network.
installer-tour-settings-network = Rejoindre un réseau Wi-Fi dans Réseau

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Clair ou sombre, à tout moment

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Vingt couleurs, ou en saisir une autre

# Title of the tour slide about Apps.
installer-tour-apps = Les applications, pour tout le reste

# Note on the Apps picture, at the list.
installer-tour-apps-many = Des milliers de programmes gratuits, de Flathub et de Debian

# Note on the Apps picture, at updates.
installer-tour-apps-updates = Des mises à jour pour tout, y compris Trindle lui-même

# Title of the tour slide about voice control.
installer-tour-voice = Parler à l'ordinateur

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = La commande vocale est dans Paramètres, puis Anneau
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = La commande vocale est dans Paramètres, puis Barre

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Appuyez une fois sur Ajouter la commande vocale. Le téléchargement fait environ 150 Mo et prend quelques minutes

# Note on the voice picture, about what to say.
installer-tour-voice-say = Touchez ensuite le milieu de l'anneau et dites le nom d'une application, « plus fort » ou « paramètres Wi-Fi »
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Maintenez ensuite le bouton du menu appuyé et dites le nom d'une application, « plus fort » ou « paramètres Wi-Fi »

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = La parole est comprise sur l'ordinateur et jamais envoyée ailleurs

# Title of the tour slide about snapshots.
installer-tour-snapshots = Revenez à l'état d'avant un changement

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle prend un instantané avant chaque mise à jour

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = En cas de panne, revenir en arrière depuis le menu de démarrage

# Name of the picture of the ring, and the head of its card.
installer-live-caption = L'anneau, avec tout à l'intérieur
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = La barre, avec son menu

# Head of the card with the three first things to do.
installer-live-begin = Pour commencer

# Name of the first thing to do.
installer-live-open = Ouvrir l'anneau
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Ouvrir le menu

# Name of the second thing to do.
installer-live-speak = Utiliser la commande vocale

# Name of the third thing to do.
installer-live-tab = Tout dans l'anneau
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = Tout dans le menu

# The choice of the dark look.
installer-live-dark = Sombre

# The choice of the light look.
installer-live-light = Clair

# Name the screen reader gives to the choice between dark and light.
installer-live-look = Clair ou sombre

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = Regarder d'abord autour

# Name of the main button that opens the installer.
installer-live-install = Installer { $name }

# Foot of the install page while room is made on the disk.
installer-step-room = Partitionnement du disque

# Foot of the install page while the disk is prepared.
installer-step-prepare = Préparation du disque

# Foot of the install page while a place is made beside another system.
installer-step-place = Création des partitions pour Trindle

# Foot of the install page while the disk is looked at.
installer-step-check = Vérification de ce qui se trouve déjà sur le disque

# Foot of the install page while another system is made smaller.
installer-step-smaller = Réduction de l'autre système

# Foot of the install page while the disk is encrypted.
installer-step-lock = Chiffrement du disque

# Foot of the install page while the TPM chip is set up.
installer-step-chip = Configuration de la puce TPM

# Foot of the install page while the system is copied.
installer-step-copy = Copie de Trindle sur le disque

# Foot of the install page while settings are written.
installer-step-settings = Écriture des réglages

# Foot of the install page while the person's account is made.
installer-step-account = Création du compte

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Retrait des fichiers utiles seulement sur la clé USB

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Ajout de Flatpak

# Foot of the install page while the start-up files are made.
installer-step-startup = Création des fichiers de démarrage

# Foot of the install page while the boot menu is set up.
installer-step-boot = Configuration du menu de démarrage

# Foot of the install page while snapshots are set up.
installer-step-snapshots = Configuration des instantanés

# Foot of the install page at the very end.
installer-step-finishing = Finalisation

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } n'a pas pu démarrer : { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } ne s'est pas terminé. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = Impossible d'écrire { $path } : { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } n'est pas un disque.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } n'est pas un disque.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = Aucun disque n'a été choisi.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Trindle ne peut pas utiliser cet identifiant de connexion.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Trindle ne peut pas utiliser ce nom d'ordinateur.

# Red line at the foot: the language cannot be used.
installer-bad-language = Trindle ne peut pas utiliser cette langue.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Trindle ne peut pas utiliser ce clavier.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Trindle ne peut pas utiliser ce fuseau horaire.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = Ce nom contient un caractère que Trindle ne peut pas utiliser.

# Red line at the foot: a password has a line break in it.
installer-bad-password = Un mot de passe ne peut pas contenir de saut de ligne.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = La seconde partie de l'installateur doit s'exécuter en tant que root.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = Le disque n'a pas de partition de démarrage à partager, donc Trindle ne peut pas s'installer à côté de ce qui s'y trouve déjà.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle n'a pas trouvé la nouvelle partition.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = Impossible de lire la taille de { $part }.

# SAFETY: needs a human review before it ships
# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle ne peut pas réduire les partitions { $fs }.

# SAFETY: needs a human review before it ships
# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle ne peut pas réduire une partition de type inconnu.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = Un mot de passe est nécessaire pour chiffrer le disque.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = Un mot de passe de 4 à 12 chiffres serait lu comme le PIN.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = Impossible de copier le système : { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = Impossible de copier le système. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = Il n'y a pas assez de place pour un fichier d'échange.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = L'espace est trop petit pour un fichier d'échange.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindle n'a pas pu lire où se trouve le fichier d'échange sur le disque.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindle n'a pas pu identifier les nouvelles partitions.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = Impossible de définir le fuseau horaire : { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle n'a pas pu installer le menu de démarrage.

# Name of that button after one press, when a second press goes ahead.
installer-sure = Confirmer l'installation

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = Voyez ce qui est ouvert, utilisez le presse-papiers et affichez le bureau d'un seul bouton

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } est la clé depuis laquelle Trindle fonctionne.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } est utilisé. Fermez ce qui l'utilise, puis choisissez-le de nouveau.

# Said beside how far the install has got, once it has started.
installer-started = Installation en cours

# The button that ends an install under way.
installer-halt = Arrêter

# Beside Stop after its first press.
installer-halt-sure = Arrêter l'installation ? L'ancien contenu du disque a déjà disparu.

# While an install is being stopped.
installer-halting = Arrêt en cours

# When Stop could not let go of the disk.
installer-halt-stuck = Trindle n'a pas pu libérer le disque. Redémarrez l'ordinateur pour réessayer.

# The copy is done and the person is still answering.
installer-step-waiting = Copie terminée. En attente des réponses.

installer-already-running = Un autre installateur est déjà en cours.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle a besoin d'au moins 1 Go de mémoire, et l'ordinateur en a moins.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = Le chiffrement du disque exige un démarrage UEFI, que l'ordinateur n'utilise pas.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = Windows sur { $part } a été mis en veille prolongée ou éteint avec le démarrage rapide. La réduire maintenant pourrait lui faire perdre ses fichiers. Démarrez Windows, choisissez Redémarrer, puis réessayez.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle est installé, mais il n'a pas pu configurer les instantanés : { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle est installé, mais il n'a pas pu ajouter les instantanés au menu de démarrage : { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = Tout n'a pas été configuré

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle n'a pas pu créer de phrase secrète. En saisir une à la place.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } n'est pas le disque qui était affiché. Choisissez de nouveau le disque.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = Le micrologiciel est en 32 bits, donc Trindle a besoin du disque entier.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } n'utilise pas de table de partitions GPT : Trindle ne peut donc pas s'installer à côté de ce qui s'y trouve déjà.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = La partition de démarrage du disque est trop petite pour être partagée, donc Trindle ne peut pas s'installer à côté de ce qui s'y trouve déjà.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle est installé, mais il n'a pas pu créer le fichier d'échange : { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindle n'a pas pu identifier { $dev } après l'avoir préparé.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = Tout ce qui se trouve sur { $disk } sera remplacé ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } s'est arrêté avant d'avoir terminé : { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = La puce TPM n'a pas pu être configurée, donc le disque demande son mot de passe à chaque démarrage de l'ordinateur.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle est installé, mais l'écran du mot de passe du disque peut utiliser un clavier américain.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle est installé, mais il n'a pas pu activer l'écran de connexion : { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle est installé, mais Flatpak n'a pas pu être ajouté : { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak est ajouté, mais ses composants resteront à sa désactivation : { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle est installé, mais il ne recevra pas encore ses propres mises à jour : { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle est installé, mais les instantanés quotidiens du dossier personnel sont désactivés. Les activer dans Réglages, Instantanés.

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle est installé, mais il n'a pas pu s'ajouter à la liste de démarrage de l'ordinateur : { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = Impossible de retirer le compte { $user } de la clé du nouveau système.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Plus petit que la mémoire de l'ordinateur : pas de veille prolongée possible.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } Go, assez pour la veille prolongée

# In the swap size list: a smaller size.
installer-swap-size = { $gb } Go

# Tip of the swap size list.
installer-swap-size-tip = Taille du fichier d'échange

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle est en cours d'installation

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle n'a trouvé aucun disque utilisable. Il lui faut 20 Go. Certains portables cachent le disque : réglez le mode de stockage du BIOS sur AHCI. Si Windows est dessus, configurez d'abord Windows pour AHCI, sinon il ne démarrera pas.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = les paquets de Flatpak sur la clé USB sont illisibles

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle est installé, mais la copie de Flatpak de la clé USB est toujours sur le disque : { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Chiffrer, déverrouiller avec la puce TPM et le PIN

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = L'ordinateur a une puce TPM. Le premier démarrage après l'installation demande une fois le mot de passe, le temps de configurer la puce. Ensuite, la puce déverrouille le disque quand le PIN est saisi, et se verrouille d'elle-même après quelques PIN incorrects. Garder le mot de passe : il sera nécessaire si le PIN est oublié, si la puce est remplacée ou si le disque est déplacé vers un autre ordinateur.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = Répéter le PIN

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = Le PIN doit avoir de 6 à 12 chiffres.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = Les deux PIN ne correspondent pas.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Saisissez deux fois le même PIN

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = Un PIN de 6 à 12 chiffres est nécessaire pour la puce.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = Le mot de passe est saisi une fois, puis la puce TPM déverrouille le disque avec le PIN.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = Le disque est chiffré. Le premier démarrage demande une fois le mot de passe du disque, le temps de configurer la puce, puis la puce déverrouille le disque avec le PIN. Noter le mot de passe sur papier et le garder en lieu sûr, loin de l'ordinateur. Sans lui, personne ne pourra jamais ouvrir le disque.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Avec Flatpak.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Sans Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle bêta
# Line under the beta heading.
installer-beta-line = Vos retours sont les bienvenus.
# Button in the beta note that opens the report window.
installer-beta-send = Signaler un problème ou donner un avis
installer-privacy-chip-bios = Nécessite un démarrage UEFI.
installer-privacy-chip-32 = Nécessite un démarrage UEFI 64 bits.
installer-chip-needs-64 = La puce TPM nécessite un démarrage UEFI 64 bits, que l'ordinateur n'a pas.
