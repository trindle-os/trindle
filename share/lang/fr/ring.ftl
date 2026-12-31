
# machine translated (French), not yet reviewed by a person.

# Tip and name of the round button that closes or puts away a ring panel, a notice or a battery card.
ring-close = Fermer

# Tip and name of a button that opens what is shown (a notification's drive, a notification's program).
ring-open = Ouvrir

# Name of the line or button that opens Settings from the ring (plugin menus, the ring's own tools).
ring-settings = Paramètres


# Line of a plugin's tray icon menu that shows its floating button again after it was closed.
ring-float-show = Afficher le bouton

# Button of the small window a plugin's menu line opens to ask for words: runs the line with the words typed.
ring-float-ask-save = Enregistrer

# Button of the same window: shuts it and runs nothing.
# SAFETY: needs a human review before it ships
ring-float-ask-cancel = Annuler

# First line of the ring's --help, printed in a terminal.
ring-cli-usage = Utilisation :

# Second line of the ring's --help, printed in a terminal: the command and where options go; the command's name is filled in.
ring-cli-command = { $program } [OPTION…]

# Line of the ring's --help, printed in a terminal, above the list of options.
ring-cli-options = Options :

# Help for the ring's --say option, printed in a terminal.
ring-cli-say = Exécuter une commande vocale à partir d'un texte, sans microphone

# Help for the ring's --background option, printed in a terminal.
ring-cli-background = Démarrer hors de vue, pour que la première ouverture soit instantanée

# Help for the ring's --show-desktop option, printed in a terminal.
ring-cli-show-desktop = Masquer toutes les fenêtres pour afficher le bureau, ou les rétablir (Super+D)

# Help for the ring's --listen option, printed in a terminal.
ring-cli-listen = Ouvrir l'anneau déjà à l'écoute d'une commande vocale, comme le fait un raccourci clavier
# Help for the ring's --listen option, printed in a terminal.
# Shown instead of ring-cli-listen when the desktop has the bar.
ring-cli-listen-bar = Ouvrir le menu de la barre déjà à l'écoute d'une commande vocale, comme le fait un raccourci clavier

# Help for the ring's --all option, printed in a terminal.
ring-cli-all = Ouvrir l'anneau avec toutes les applications affichées autour
# Help for the ring's --all option, printed in a terminal.
# Shown instead of ring-cli-all when the desktop has the bar.
ring-cli-all-bar = Ouvrir le menu de la barre avec toutes les applications affichées

# Help for the ring's --power option, printed in a terminal.
ring-cli-power = Ouvrir les options d'alimentation de l'anneau : fermer la session, redémarrer et éteindre
# Help for the ring's --power option, printed in a terminal.
# Shown instead of ring-cli-power when the desktop has the bar.
ring-cli-power-bar = Ouvrir les options d'alimentation de la barre : fermer la session, redémarrer et éteindre

# Help for the ring's --favourites option, printed in a terminal.
ring-cli-favourites = Ouvrir la page des favoris dans les paramètres

# Help for the ring's --restyle option, printed in a terminal.
ring-cli-restyle = Appliquer tout de suite une nouvelle apparence depuis les paramètres (clair ou sombre, ou une nouvelle couleur d'accent)

# Help for the ring's --corners option, printed in a terminal.
ring-cli-corners = Recréer les zones tactiles des coins du haut

# Help for the ring's --notes option, printed in a terminal.
ring-cli-notes = Déplacer le contrôle du clavier vers les notifications à l'écran (Super+N)

# Help for the ring's --float option, printed in a terminal.
ring-cli-float = Donner le contrôle du clavier au bouton flottant d’un module, puis au suivant (Super+B)

# Error printed in a terminal when the ring is given an option it does not know.
ring-cli-unknown = option inconnue { $option }

# Error printed in a terminal when --say is given no words.
ring-cli-missing-say = argument manquant pour --say
# Error printed in a terminal when --say or --listen is run other than by a keyboard shortcut.
ring-cli-key-only = --say et --listen ne fonctionnent que depuis un raccourci clavier

# SAFETY: needs a human review before it ships
# Tip of the round button on an app's menu that removes the app.
ring-uninstall = Désinstaller

# SAFETY: needs a human review before it ships
# Line that replaces the uninstall button while the app is being removed.
ring-uninstalling = Désinstallation en cours

# SAFETY: needs a human review before it ships
# Line that replaces the uninstall button once the app is removed.
ring-uninstalled = Désinstallée

# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
ring-take-off = Retirer de l'anneau
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
# Shown instead of ring-take-off when the desktop has the bar.
ring-take-off-bar = Retirer de la barre

# Line that replaces that button while the app is being taken off the ring.
ring-taking-off = Retrait en cours

# Line that replaces that button once the app is off the ring.
ring-taken-off = Retirée

# Name of the ring's round button that opens Apps.
ring-tool-apps = Applications

# Name of the ring's round button that opens Activity.
ring-tool-activity = Activité

# Name of the ring's round button that opens Drives.
ring-tool-drives = Disques

# Name of the ring's round button that takes a screenshot.
ring-tool-screenshot = Capture d'écran

# Name of the ring's round button that opens the clipboard page.
ring-tool-clipboard = Presse-papiers

# Name of the ring's round button that opens the notifications page.
ring-tool-notifications = Notifications

# Name of the ring's round button that starts the magnifier.
ring-tool-magnifier = Loupe

# Name of the ring's round button that picks a colour from the screen.
ring-tool-eye-dropper = Pipette

# Name of the ring's round button that opens the report a problem window.
ring-tool-report = Signaler un problème ou donner un avis

# Line in the ring when the item that was pressed is not there any more.
ring-gone = Cet élément n'existe plus.

# Line in the ring when nothing could open the item that was pressed.
ring-could-not-open = Trindle ne peut pas l'ouvrir.

# Line in the ring while it listens to a spoken command.
ring-listening = À l'écoute… Dire une commande.

# Line in the ring while it works out what was said.
ring-working-out = Traitement en cours…

# Answer to the spoken command to close windows when none are open.
ring-nothing-to-close = Rien à fermer

# Answer to the spoken question what the time is: the time as 24 hour clock, then the weekday, day and month.
ring-voice-time = Il est { $time }, le { $date }

# Answer to the spoken command to change brightness when the screen has no brightness control.
ring-brightness-fixed = La luminosité ne peut pas être modifiée depuis l'anneau
# Answer to the spoken command to change brightness when the screen has no brightness control.
# Shown instead of ring-brightness-fixed when the desktop has the bar.
ring-brightness-fixed-bar = La luminosité ne peut pas être modifiée depuis la barre

# Answer to the spoken command for the on-screen keyboard when it is not installed.
ring-keyboard-missing = Le clavier à l'écran n'est pas installé

# Screen reader name of the ring of open windows.
ring-open-windows = Fenêtres ouvertes

# Tip of the button on a window's menu that brings a minimised window back.
ring-window-restore = Restaurer

# Tip of the button on a window's menu that minimises it.
ring-window-minimise = Réduire

# Tip of the button on a window's menu that brings a maximised window back to its size.
ring-window-restore-size = Restaurer la taille

# Tip of the button on a window's menu that maximises it.
ring-window-maximise = Agrandir

# Tip of the button on a window's menu that moves the window to another desktop; { $n } is that desktop's number.
ring-window-move-desktop = Déplacer vers le bureau { $n }
# Tip of the marked button on a window's menu for the desktop the window is on; { $n } is its number.
ring-window-on-desktop = Sur le bureau { $n }
# Tip of the ring's desktops button; { $n } is the desktop showing and { $count } how many there are.
ring-desktops = Bureau { $n } sur { $count }
# Tip of a button in the ring's card of desktops that goes to that desktop; { $n } is its number.
ring-desktop-go = Aller au bureau { $n }
# SAFETY: needs a human review before it ships
# Tip of the button on a window's menu that stops a program that does not answer.
ring-window-force-close = Forcer la fermeture

# Name and screen reader name of the button in the ring that shows every app.
ring-all-apps = Toutes les applications
ring-bar-letters = Applications par première lettre

# Name of the ring's round button that opens the power page.
ring-power = Alimentation

# Screen reader description of the ring's power button.
ring-power-spoken = Fermer la session, redémarrer ou éteindre

# Screen reader name of the ring's results while something is typed.
ring-finding = Recherche de { $typed }

# Screen reader name of the time and date in the middle of the ring; pressing it opens Settings, Date and time.
ring-date-time = Date et heure

# Tip of the button on an app's menu that opens another window of an app already running.
ring-new-window = Nouvelle fenêtre

# Tip of the button on an app's menu that closes its windows.
ring-close-window =
    { $n ->
        [one] Fermer la fenêtre
        [many] Fermer les { $n } fenêtres
       *[other] Fermer les { $n } fenêtres
    }

# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
ring-star-unpin = Détacher de l'anneau
# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
# Shown instead of ring-star-unpin when the desktop has the bar.
ring-star-unpin-bar = Détacher de la barre

# Tip of the star on the menu of a favourite app: removes it from the favourites.
ring-star-remove = Retirer des favoris

# Tip of the star on the menu of an app: adds it to the favourites.
ring-star-add = Ajouter aux favoris

# Screen reader name of the red button that shows why an uninstall failed.
ring-not-done = Afficher la raison

# Note on an app's menu when the middle of the ring has no room for another favourite; the number is how many it holds.
ring-middle-full = Maximum de { $n } favoris atteint

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: lock the screen.
ring-power-lock = Verrouiller

# Choice on the ring's power page: start the screensaver.
ring-power-screensaver = Économiseur d'écran

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: put the computer to sleep.
ring-power-suspend = Mettre en veille

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: hibernate.
ring-power-hibernate = Mettre en veille prolongée

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: log out.
ring-power-log-out = Fermer la session

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: restart the computer.
ring-power-restart = Redémarrer

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: turn the computer off.
ring-power-shut-down = Éteindre

# SAFETY: needs a human review before it ships
# Line in the ring when a spoken or typed power choice needs a click to confirm.
ring-power-only-click = Cliquez pour confirmer.

# Line in the ring when something other than the person tried to shut the computer down.
ring-power-only-own = Éteindre avec la souris ou le clavier de l'ordinateur lui-même.

# SAFETY: needs a human review before it ships
# Line in the ring when the power page closed because a program pressed a key.
ring-power-closed = La page d'alimentation s'est fermée, car un programme a envoyé un appui sur une touche.

# Said in the middle of the ring when Close is chosen on a plugin's icon and none of its windows are open.
ring-plugin-not-open = Rien d’ouvert à fermer

ring-startup-add = Lancer à l'ouverture de session

ring-startup-remove = Ne plus lancer à l'ouverture de session

# Help for the option that opens the shortcut list, or closes it when it is showing.
ring-cli-shortcuts = Afficher ou masquer la liste des raccourcis clavier (Super et K, sauf modification dans Réglages)

# Tip on the app menu's red button when removing the app did not work.
ring-uninstall-failed = Impossible de la désinstaller.

# Shorter name of the Sound and video piece of All apps, for when the full name does not fit along it.
ring-category-media-short = Son

# Line in the ring when a spoken command, such as turning the sound down, did not work.
ring-voice-failed = Impossible d'exécuter cette commande.

# Said under the ring when sleep, log out, restart or shut down is pressed while Trindle is being installed.
ring-power-installing = Trindle est en cours d'installation. Attendez la fin.

# Help for the option that moves the keyboard onto the bar.
ring-cli-bar = Déplacer le contrôle du clavier vers la barre, quand elle est utilisée (Super+T)

# Screen reader name of the bar.
ring-bar = Barre

# Choice on the right click of a tool in the bar's tools list: take it out of the list.
ring-bar-hide = Masquer

# Tip and screen reader name of the bar button with a spanner, which opens the list of tools; also the list's name.
ring-bar-tools = Outils
# Choice on the right click of a hidden tool in the bar's tools list: list it again.
ring-bar-unhide = Afficher
# Tip of the eye at the top of the bar's tools list, which shows the hidden tools too, greyed; and while they show.
ring-bar-eye-on = Afficher les masqués
ring-bar-eye-off = Masquer les masqués
# Said by the screen reader after the name of a hidden tool in the bar's tools list.
ring-bar-hidden-said = masqué

# Tip and screen reader name of the bar button with a star and a list, which opens the list of every favourite; also the list's name.
ring-bar-favourites = Favoris
# Tip of the button at the head of a favourite's menu with the bar: keep it on the bar as an icon, or take it off (it stays a favourite).
ring-bar-keep = Garder dans la barre
ring-bar-take-off = Retirer de la barre
# Said by the screen reader after the name of a favourite kept on the bar, in the favourites list.
ring-bar-kept-said = gardé dans la barre
# Red line above the bar when a tool was hidden or put back but the choice could not be saved, so the strip is as it was.
ring-bar-tools-not-kept = Non enregistré. La barre est restée telle quelle.

# Choice on the menu of a tray icon the bar does not show: put it back on the bar.
ring-bar-add = Afficher

# Said by the screen reader after a window's title on the bar, parted by commas: the window is in front, put away, or asking to be looked at.
ring-bar-window-front = au premier plan

ring-bar-window-minimised = réduite

ring-bar-window-attention = demande de l'attention

# Tip of the button at the end of the bar's windows when they do not all fit; it opens the rest.
ring-bar-more-windows =
    { $count ->
        [one] Une fenêtre de plus
       *[other] { $count } fenêtres de plus
    }

# Screen reader name of the clock on the bar: the time, then the date.
ring-bar-clock = { $time }, { $date }

# Screen reader name of the bar's menu of apps.
ring-bar-menu = Apps

# Tip of the app menu button that starts the app on the second graphics card; shown only on a computer with two.
ring-other-gpu = Utiliser l'autre carte graphique
ring-layout = Disposition: { $name }
