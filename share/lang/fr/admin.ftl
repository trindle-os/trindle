
# machine translated (French), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = Cet identifiant ne peut pas être utilisé.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = Cet identifiant est trop long.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-none = Il n'y a personne qui s'appelle { $name }.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-system = { $name } est un compte système, Trindle ne l'a donc pas modifié.

# Red words in Settings when no password reached the helper that sets it.
# SAFETY: needs a human review before it ships
admin-password-none = Aucun mot de passe n'a été donné.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
# SAFETY: needs a human review before it ships
admin-password-short =
    { $n ->
        [one] Le mot de passe doit comporter au moins { $n } caractère.
        [many] Le mot de passe doit comporter au moins { $n } de caractères.
       *[other] Le mot de passe doit comporter au moins { $n } caractères.
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = Un mot de passe ne peut pas contenir de saut de ligne.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-exists = { $name } existe déjà.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-only-admin = { $name } est le seul administrateur, il doit donc le rester.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = Le compte connecté ne peut pas être supprimé.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-delete-picture-kept = Trindle a supprimé le compte de { $name }, mais n'a pas pu retirer sa photo de l'écran de connexion : { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = Cette image est trop grande.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = Ce n'est pas une image créée par Trindle.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle n'a pas pu donner à l'écran de connexion l'accès au dossier des images : { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = Ce n'est pas un nom de langue.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle n'a pas pu lire la liste des langues de Debian : { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian ne reconnaît pas la langue { $code }.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = Un nom d'ordinateur ne peut contenir que des lettres, des chiffres et des traits d'union. Il peut compter jusqu'à 63 caractères et ne peut ni commencer ni finir par un trait d'union.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = La limite de charge est active pour l'instant, mais elle est perdue à l'extinction de l'ordinateur : { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = La charge complète est activée pour l'instant, mais la limite revient au prochain démarrage de l'ordinateur : { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-sharing-still-on = Les autres ordinateurs peuvent encore se connecter, car Trindle n'a pas pu désactiver le partage : { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = Ce n'est pas un identifiant de module.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = Cette personne n'existe pas.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = Cette personne n'a pas de dossier.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Trindle n'a pas pu enregistrer la liste des modules autorisés : { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = Ce module n'existe pas.

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = Rien n'a été mis à jour. Trindle n'a pas pu déterminer quelle version de lui-même est installée, il n'a donc pas pu exclure sa propre mise à jour.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = Installation des mises à jour

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = Attente de quelques minutes après la dernière mise à jour

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = Rangement

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Installation de Trindle

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = Ce n'est pas un nom de paquet.

# Red words when the package to remove is not installed.
# SAFETY: needs a human review before it ships
admin-package-not-installed = Ce paquet n'est pas installé.

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = Ce n'est pas un appareil connu de fwupd.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first } ; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle ne sait pas qui a demandé d'activer Tailscale.

# Red words in Settings when the site blocking did not start in time.
# SAFETY: needs a human review before it ships
admin-blocking-late = Le blocage n'a pas démarré à temps.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
# SAFETY: needs a human review before it ships
admin-blocking-not-off = Le blocage n'est pas entièrement désactivé : { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle n'a pas pu remettre { $path } en place : { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = Ce n'est pas un nom de site.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = Ce serveur n'existe pas.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool } : { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } s'est arrêté avant d'avoir reçu tout ce dont il avait besoin, le travail n'est donc pas terminé : { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } a échoué.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
admin-file-not-removed = Trindle n'a pas pu supprimer { $path } : { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = Rien n'a été modifié, car Trindle n'a pas pu lire { $path } : { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle n'a pas non plus pu tout remettre dans son état précédent : { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = Cette durée ne fait pas partie des choix.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle ne trouve pas les instantanés du dossier personnel.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = Il y a un fichier à l'emplacement où devrait se trouver le dossier des instantanés du dossier personnel.

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle ne sait pas qui a demandé.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = Ne s'exécute que par pkexec.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
# SAFETY: needs a human review before it ships
admin-share-computer-invalid = Ce n'est pas un nom d'ordinateur.

# Red words in Folders when the name of the shared folder is not one.
# SAFETY: needs a human review before it ships
admin-share-name-invalid = Ce n'est pas un nom de dossier partagé.

# Red words in Folders when the address of the computer is not an address.
# SAFETY: needs a human review before it ships
admin-share-address-invalid = Ce n'est pas une adresse d'ordinateur.

# Red words in Folders when the path of the shared folder is not one.
# SAFETY: needs a human review before it ships
admin-share-path-invalid = Ce n'est pas le chemin d'un dossier partagé.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = Seuls les dossiers partagés du compte peuvent être fermés ici.

# Red words in Folders when no shared folder is open at the place named.
# SAFETY: needs a human review before it ships
admin-share-not-open = Aucun dossier partagé n'est ouvert à cet endroit.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
# SAFETY: needs a human review before it ships
admin-share-folder-changed = Quelque chose a modifié { $path } depuis que Trindle l'a mis en place, rien n'y est donc connecté.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
# SAFETY: needs a human review before it ships
admin-share-private-changed = { $path } a changé depuis le passage de Trindle.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path } : { $why }

# Red words in Folders when no more shared folders can be opened.
# SAFETY: needs a human review before it ships
admin-share-too-many = Trop de dossiers partagés sont ouverts.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } n'est pas installé. Il se trouve dans le paquet Debian { $package }.

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle n'a pas pu lire les informations de connexion.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle n'a pas pu lire ce qui est monté : { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = Un programme utilise encore quelque chose dans le dossier. Fermer le programme, puis réessayer.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = Cet ordinateur ne répond pas. Le dossier partagé se ferme à la fermeture de session.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = Mot de passe administrateur requis pour un ordinateur hors du réseau local.

# Red words when the number given for a person is not a user number.
# SAFETY: needs a human review before it ships
admin-user-id-invalid = Ce n'est pas un identifiant d'utilisateur.

# Red words in Settings when the group that may share folders could not be made.
# SAFETY: needs a human review before it ships
admin-sharing-group = Trindle n'a pas pu créer le groupe sambashare.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Récupération de Samba

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = Mise en place du partage

# Red words in Settings when a sharing password is set before sharing is set up.
# SAFETY: needs a human review before it ships
admin-sharing-not-set-up = Le partage n'est pas encore en place. Partagez d'abord un dossier.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = L'ordinateur est encore visible sur le réseau : { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = Ce n'est pas un numéro d'instantané.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = Pris dans les réglages

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle n'a pas pu savoir sur quel disque se trouve le système.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
# SAFETY: needs a human review before it ships
admin-system-subvolume = Le système n'est pas dans un sous-volume Btrfs à lui seul, Trindle ne peut donc pas le remplacer par un instantané.

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle n'a pas pu récupérer la clé de signature depuis { $url }.

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = Cette adresse n'a pas renvoyé de clé de signature.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = La clé de signature de { $url } ne correspond pas à la clé connue. Rien n'a été ajouté.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = Rien n'a été modifié, car Trindle n'a pas pu lire { $path } : { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = Récupération de sa clé de signature

# Second line of the progress while a source is added.
admin-step-adding-source = Ajout et lecture de sa liste

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle n'a pas pu utiliser la source. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle n'a pas pu utiliser la source, il l'a donc retirée. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-tailscale-operator = { $user } ne peut pas encore l'activer ni le désactiver : { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle n'a pas pu le démarrer pour { $user } : { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-claude-kvm = Trindle n'a pas pu autoriser { $user } à utiliser des machines virtuelles, dont Cowork a besoin : { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-docker = Trindle n'a pas pu autoriser { $user } à l'utiliser sans mot de passe : { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } est installé, mais Trindle n'a pas pu terminer sa configuration : { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = Installation

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = Ce n'est pas l'une des sources prêtes à l'emploi.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } n'est pas conçu pour ce type d'ordinateur ({ $arch }).

# Last line of the progress while a program is installed.
admin-step-setting-up = Configuration

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = Chaque adresse doit être une simple adresse web qui commence par https://.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = La suite et les composants doivent être des mots simples.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = Ce n'est pas un nom de paquet.

# First line of the progress while a source and its program are taken away.
admin-step-removing = Retrait

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = Nouvelle lecture des listes

# Red words in Apps when the source to remove was not added by Trindle.
admin-source-not-ours = Seules les sources ajoutées par Trindle peuvent être retirées ici.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = La source est toujours là : { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
# SAFETY: needs a human review before it ships
admin-snapshot-missing = L'instantané { $n } n'est pas sur le disque.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-not-ready = Rien n'a été modifié, car Trindle n'a pas pu préparer l'instantané. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-aside = Trindle n'a pas pu mettre le système actuel de côté : { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-stranded = Le système actuel s'appelle maintenant { $aside } au lieu de { $sub }, et l'ordinateur ne démarrera pas tant qu'il ne s'appellera pas de nouveau { $sub } : { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-snapshots-across = Trindle n'a pas pu déplacer les instantanés : { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first } ; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-in-place = Trindle n'a pas pu mettre l'instantané en place : { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-list = Trindle n'a pas pu mettre à jour la liste des systèmes mis de côté : { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
# SAFETY: needs a human review before it ships
admin-restore-not-removed = Trindle n'a pas pu supprimer { $names }.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = Supprimés, plus nécessaires : { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = Toutes les mises à jour n'ont pas été installées. Retenues : { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = La fonction « { $feature } » est désactivée, car son pilote ({ $driver }, DKMS) ne se compile pas encore pour le nouveau noyau Linux.

admin-driver-off = Le pilote ({ $driver }, DKMS) ne se compile pas encore pour le nouveau noyau Linux. Les fonctions qui en ont besoin sont désactivées.

# Said once after the drivers that are off.
admin-driver-off-rest = Le noyau et le reste de la mise à jour ont été installés.

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = caméra virtuelle

admin-language-in-use = { $code } est la langue de démarrage de l'ordinateur, elle ne peut donc pas être supprimée.

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = Aucun ralentissement « split-lock » à désactiver.

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle n'a pas trouvé ce disque, ou c'est le disque du système.

# The drive could not be closed where it was open.
admin-games-drive-busy = Le disque est utilisé. Fermez les fichiers ou les programmes ouverts dessus, puis réessayez : { $why }

# Another software change has the read-only system open.
admin-system-busy = Une autre modification de logiciel est en cours. Réessayez quand elle sera terminée.

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = Rien n'a été modifié, car Trindle n'a pas pu déverrouiller le système : { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle n'a pas pu reverrouiller le système. Il est verrouillé au prochain démarrage : { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle n'a pas pu garder /usr/local modifiable : { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = Seul root peut l'exécuter, et pas avec pkexec.

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Btrfs requis.

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = L'instantané est en place et l'ordinateur démarre à partir de lui. Trindle n'a pas pu finir de nettoyer l'ancien système et réessaie au prochain démarrage de l'ordinateur : { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = Au plus { $most } ports peuvent être ouverts.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle n'a pas pu enregistrer la liste des ports ouverts : { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = Le pare-feu est toujours activé : { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = Le module demande maintenant d'autres ports réseau que ceux autorisés. L'autoriser à nouveau pour les ouvrir.

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = Un programme ne peut être ajouté que pour la personne qui le demande.

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = Une autre restauration a utilisé le même nom il y a un instant. Attendez quelques secondes, puis réessayez.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle n'a pas pu déconnecter { $path } : { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
        [one] 1 dossier partagé n'a pas répondu, il est donc toujours connecté. Il est déconnecté à l'arrêt de l'ordinateur.
       *[other] { $n } dossiers partagés n'ont pas répondu, ils sont donc toujours connectés. Ils sont déconnectés à l'arrêt de l'ordinateur.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle n'a pas pu désactiver le fichier d'échange { $path } : { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle n'a pas pu réactiver le fichier d'échange { $path } : { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } n'est pas un fichier d'échange du système.

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle n'utilisera pas le fichier d'échange { $path }, car d'autres pourraient modifier ou lire { $why }.

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle n'a pas pu trouver où se trouve maintenant le fichier d'échange. La sortie d'hibernation peut échouer.

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = L'hibernation refonctionne après un redémarrage.

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = La puce est déjà en cours de configuration. Attendez la fin.

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = Mot de passe du disque incorrect.

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = Trop de mots de passe incorrects. Attendez une minute, puis réessayez.

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = La puce a déverrouillé le disque au dernier démarrage. Rien à faire.

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = Le disque a changé depuis le démarrage. Redémarrez et réessayez.

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = Puce de sécurité introuvable. Activez-la dans le BIOS et réessayez.

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = clevis, l'outil qui configure la puce, n'est pas installé.

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = Le disque n'a plus de place pour une autre clé.

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = Puce non configurée. Le mot de passe ouvre toujours le disque.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = Des fichiers de démarrage ont changé hors d'une mise à jour, donc la puce n'a pas été configurée.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = Ce démarrage n'a pas utilisé les fichiers de démarrage actuels. Redémarrez, puis réessayez.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = Le BIOS charge un pilote ou un programme depuis un disque avant Trindle, donc la puce n'a pas été configurée. Désactivez-le dans le BIOS, puis redémarrez.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = Ce n'est pas le démarrage habituel de Trindle, donc la puce n'a pas été configurée. Le disque s'ouvre toujours avec son mot de passe.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = Secure Boot est désactivé, donc la puce n'a pas été configurée. Activez-le dans le BIOS, puis redémarrez.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Les clés Secure Boot ont changé, la puce n'a donc pas été configurée.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = La puce n'ouvre plus le disque, donc un mot de passe oublié ne peut pas être remplacé.


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = Le menu de démarrage ne peut pas être modifié tant que l'ordinateur fonctionne depuis un instantané. Redémarrez-le d'abord normalement.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = Aucun menu de démarrage modifiable par Trindle.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = Le menu de démarrage est déjà en cours de modification. Réessayez dans un instant.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle n'a pas pu enregistrer le choix du menu de démarrage : { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = La création du menu de démarrage a pris trop de temps, il est donc resté tel quel.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle n'a pas pu créer le menu de démarrage : { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = Non installé, car cela supprimerait { $list }.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = Ce n'est pas l'un des extras.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = Non retiré, car cela supprimerait aussi { $list }.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = Impossible de supprimer { $place } : { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = Le dossier personnel de { $name } n'est pas le sien, les données de Flatpak qu'il contient ont donc été conservées.

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = Impossible d'ouvrir le dossier personnel de { $name }, les données de Flatpak qu'il contient ont donc été conservées : { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = La copie du pilote Wi-Fi n'est pas sur l'ordinateur.

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = Non installé, car { $path } a pu être modifié.

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = Non installé, car la copie du pilote Wi-Fi est endommagée.

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = Non installé, car cela nécessiterait aussi { $list } depuis Internet.

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = La copie du pilote Wi-Fi est prévue pour un autre noyau Linux. Branchez un câble, ou un téléphone en USB, puis ouvrez Plus.

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Le pilote Wi-Fi ne peut pas être compilé pour le noyau actuel, il a donc été retiré.

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = Avec le démarrage sécurisé activé, le pilote ne fonctionne qu'une fois Trindle installé. Installer Trindle, puis y installer le pilote.

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = Utilisez uniquement des lettres et des chiffres, 64 au maximum.

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = La clé du pilote n'est pas sur l'ordinateur. Installer d'abord le pilote.

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = Aucune mémoire compressée modifiable par Trindle.

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = La mémoire compressée n'a pas pu être activée : { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = La mémoire compressée n'a pas pu être désactivée : { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = Une mise à jour de sécurité était encore en cours d'installation après { $seconds } secondes, donc l'ordinateur s'est éteint sans attendre davantage.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Des applications Flatpak sont ouvertes : { $list }. Fermer d'abord ces applications, puis désactiver Flatpak.

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = Ces paquets n'étaient pas sur l'ordinateur avant l'installation de Flatpak et y sont toujours : { $list }.

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Impossible de lire la liste des paquets conservée d'avant l'installation de Flatpak, ce qui reste n'a donc pas été vérifié : { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = un disque ou un partage est monté à l'intérieur

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = Rien n'a été mis à jour. Les sources des mises à jour n'ont pas pu être lues.

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = Le PIN doit avoir de 6 à 12 chiffres.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } ne peut pas se connecter, donc Trindle n'a rien modifié.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = La connexion automatique n'a pas pu être activée. Les réglages de l'écran de connexion sont introuvables.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = La connexion automatique est déjà réglée autrement, donc Trindle n'a rien modifié.

admin-cache-changed = Les fichiers de { $path } ont changé pendant la copie, donc rien n'a été déplacé.
admin-cache-kept = { $path } est conservé : tout ce qu'il contient ne se trouve pas dans le nouveau dossier.
admin-cache-refused = { $path } a été laissé tel quel : c'est un lien, un point de montage ou ce n'est pas le dossier de la personne.
admin-cache-failed = Le cache de { $name } n'a pas été converti en sous-volume : { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = PIN incorrect.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = Le nouveau mot de passe fonctionne. L'ancien n'a pas pu être retiré.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = Les fichiers de démarrage ne correspondent pas aux paquets installés, donc rien n'a été réparé.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = Le dossier de démarrage de secours contient le chargeur d'un autre système, donc rien n'a été réparé.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = Le BIOS démarre d'abord autre chose que Trindle, donc rien n'a été réparé.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = Le BIOS charge un pilote ou un programme depuis un disque avant Trindle, donc rien n'a été réparé.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = Les fichiers de démarrage ne peuvent pas être réparés depuis un instantané. Redémarrez d'abord normalement.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = Mot de passe administrateur requis pour un ordinateur jamais utilisé auparavant.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = L'appareil a changé depuis son affichage. Rien n'a été associé.

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = Seul clavier connecté. Connectez d'abord un autre clavier.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = Mettez d'abord l'appareil en mode d'association. Rien n'a été supprimé.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = Aucun écran pour afficher le code d'association. Rien n'a été supprimé.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = Le Bluetooth est ouvert à d'autres programmes. Rien n'a été associé.
