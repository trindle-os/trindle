
# machine translated (French), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = Mot de passe administrateur

# SAFETY: needs a human review before it ships
# Under the heading: whose password the box is for; the person's name comes in.
polkit-password-for = Mot de passe de { $user }

# SAFETY: needs a human review before it ships
# Button that lets the step go ahead once the password is typed.
polkit-allow = Autoriser

# SAFETY: needs a human review before it ships
# Button that stops the step and closes the question.
polkit-cancel = Annuler

# Said when the password typed is not accepted, and the question is asked again.
polkit-not-accepted = Mot de passe incorrect. Réessayez.

# Name a screen reader speaks for the password question window.
polkit-spoken = Mot de passe

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] Une autre demande attend.
       *[other] { $n } autres demandes attendent.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Disques a besoin du mot de passe d'un administrateur pour faire un instantané avant de libérer de la place.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Disques a besoin du mot de passe d'un administrateur pour désactiver le fichier d'échange pendant qu'il libère de la place.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Disques a besoin du mot de passe d'un administrateur pour réactiver le fichier d'échange.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = Activer la mise à jour automatique

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = Désactiver la mise à jour automatique

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = Ajouter la personne { $name }

polkit-step-password = Changer le mot de passe de { $name }

polkit-step-admin-on = Faire de { $name } un administrateur

polkit-step-admin-off = Retirer à { $name } le rôle d'administrateur

polkit-step-delete = Supprimer la personne { $name } et ses fichiers

polkit-step-face = Changer l'image de { $name }

polkit-step-face-remove = Retirer l'image de { $name }
polkit-step-hands-clicker = Garder l'aide au clic activée à l'ouverture de session
polkit-step-hands-plugin = Garder le choix de la souris et du clavier pour { $name }

polkit-step-chip-reseal = Renouveler le déverrouillage du disque par puce

polkit-step-locale = Ajouter la langue { $name }

polkit-step-locale-remove = Retirer la langue { $name }

polkit-step-hostname = Renommer l'ordinateur en { $name }

polkit-step-apt-refresh = Rechercher les mises à jour de Debian

polkit-step-apt-upgrade = Mettre à jour les paquets Debian et Trindle

polkit-step-apt-upgrade-named =
    { $count ->
        [one] Mettre à jour le paquet Debian { $names } et Trindle
       *[other] Mettre à jour { $count } paquets Debian et Trindle : { $names }
    }

polkit-step-apt-upgrade-debian = Mettre à jour les paquets Debian

polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Mettre à jour le paquet Debian { $names }
       *[other] Mettre à jour { $count } paquets Debian : { $names }
    }

polkit-step-apt-upgrade-trindle = Mettre à jour Trindle

polkit-step-source-add = Installer { $name }

polkit-step-source-custom = Ajouter la source de logiciels { $name }

polkit-step-source-remove = Retirer { $name }

polkit-step-charge-limit-on = Limiter la charge à 80 %

polkit-step-charge-limit-off = Autoriser la charge à 100 %

polkit-step-boot-menu-shown = Afficher le menu de démarrage

polkit-step-boot-menu-hidden = Masquer le menu de démarrage

polkit-step-update-checks-on = Activer la recherche de mises à jour

polkit-step-update-checks-off = Désactiver la recherche de mises à jour

polkit-step-security-updates-on = Activer les mises à jour de sécurité automatiques

polkit-step-security-updates-off = Désactiver les mises à jour de sécurité automatiques

polkit-step-radio-wifi = Activer le Wi-Fi

polkit-step-radio-bluetooth = Activer le Bluetooth
polkit-step-bluetooth-off = Désactiver le Bluetooth
polkit-step-bluetooth-hide = Masquer l'ordinateur aux autres appareils

polkit-step-firewall-sharing-on = Permettre aux autres ordinateurs d'accéder aux dossiers partagés

polkit-step-firewall-sharing-off = Empêcher les autres ordinateurs d'accéder aux dossiers partagés

polkit-step-firewall-on = Activer le pare-feu

polkit-step-firewall-off = Désactiver le pare-feu

polkit-step-firewall-plugin = Ouvrir les ports du pare-feu pour le plugin { $name }

polkit-step-firewall-plugin-close = Fermer les ports du pare-feu du plugin { $name }

polkit-step-firewall-port-open = Ouvrir le port { $name } du pare-feu

polkit-step-firewall-port-close = Fermer le port { $name } du pare-feu

polkit-step-firmware-update = Mettre à jour le micrologiciel

polkit-step-firmware-update-named = Mettre à jour le micrologiciel de { $names }

polkit-step-tailscale-on = Activer Tailscale

polkit-step-tailscale-off = Désactiver Tailscale

polkit-step-remove = Retirer { $name }

polkit-step-install = Installer { $name }

polkit-step-flatpak-on = Installer Flatpak

polkit-step-flatpak-off = Retirer Flatpak et ses applications

polkit-step-wifi-driver-install = Installer le pilote Wi-Fi


polkit-step-dns-on = Activer le DNS privé

polkit-step-dns-off = Désactiver le DNS privé

polkit-step-dns-allow = Ne jamais bloquer { $name }

polkit-step-dns-block = Bloquer { $name } de nouveau

polkit-step-dns-provider = Utiliser { $name } pour le DNS privé

polkit-step-plugin-catalogue-restart = Redémarrer le catalogue de plugins

polkit-step-snapshot-create = Faire un instantané

polkit-step-snapshot-delete = Supprimer l'instantané { $name }

polkit-step-snapshot-restore = Restaurer l'instantané { $name }

polkit-step-snapshot-forget = Supprimer le système conservé après la restauration

polkit-step-zram-on = Activer la mémoire compressée

polkit-step-zram-off = Désactiver la mémoire compressée

polkit-step-home-snapshots-on = Activer les instantanés du dossier personnel

polkit-step-home-snapshots-off = Désactiver les instantanés du dossier personnel

polkit-step-home-snapshots-keep = Changer la durée de conservation des instantanés du dossier personnel

polkit-step-home-snapshots-clear = Supprimer tous les instantanés du dossier personnel

polkit-step-split-lock-on = Activer le ralentissement des verrous scindés

polkit-step-split-lock-off = Désactiver le ralentissement des verrous scindés

polkit-step-games-drive = Utiliser le disque pour les jeux

polkit-step-games-drive-forget = Cesser d'utiliser le disque pour les jeux

polkit-step-voice-install = Installer Voice

polkit-step-voice-remove = Retirer Voice

polkit-step-voice-tools-remove = Retirer les outils de Voice

polkit-step-mount = Monter le partage { $name }

polkit-step-unmount = Démonter le partage { $name }

polkit-step-unmount-all = Démonter tous les partages

polkit-step-sharing-setup = Configurer le partage de dossiers

polkit-step-sharing-password = Changer le mot de passe de partage

polkit-step-read-only-on = Activer la protection du système

polkit-step-read-only-off = Désactiver la protection du système

# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Modifier les réglages du système

# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } et { $n } de plus

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = Exécuter { $name } en tant qu'administrateur

# The live system's installer asking for the password.
polkit-run-installer = Installer Trindle

# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = Exécuter le plugin { $name } en tant qu'administrateur

# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (demandé par { $asker })

# When only the program that asked is known.
polkit-asked-only-by = Accès administrateur pour { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = Connecter { $name } automatiquement

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = Ne plus connecter { $name } automatiquement

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Passer le déverrouillage du disque à la puce

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Définir le mot de passe du disque

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Afficher le code du téléphone
polkit-step-chip-repair = Réparer les fichiers de démarrage
polkit-step-smb-new = Ouvrir un dossier partagé sur un ordinateur jamais utilisé auparavant
polkit-step-smb-outside = Ouvrir un dossier partagé hors du réseau local
polkit-step-hands-clicker-off = Désactiver l'aide au clic
polkit-step-hands-plugin-drop = Supprimer le choix de la souris et du clavier pour { $name }

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = Activer la lecture à voix haute
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = Activer le clavier à l'écran
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = Traiter { $name } comme un vrai clavier ou une vraie souris
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = Associer { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Associer le clavier { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Associer la souris { $name }
polkit-ask-forget = Retirer { $name }
polkit-pair-code = Saisir sur le clavier, puis appuyer sur Entrée
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = Rendre l'ordinateur visible pour les autres appareils
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = Laisser { $name } contrôler le clavier, la souris et le presse-papiers
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = Laisser { $name } partager la souris et le clavier avec un autre ordinateur
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = Partager { $name } avec les programmes d'IA
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = Mot de passe
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = Mot de passe non saisi
