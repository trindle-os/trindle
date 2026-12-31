# machine translated (French), not yet reviewed by a person.

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = Clavier et souris

# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = disposition langue saisie verrouillage majuscules clavier à l'écran bouton anneau souris pavé tactile pointeur vitesse toucher clic défilement molette plus lent plus rapide naturel gaucher module raccourci touches remapper changer échanger ctrl échap super alt mac boutons latéraux appui court maintenu créés par des programmes keyd

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = Saisie en { $layout }.

# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = Alt et Maj basculent vers { $layout }.

# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Caps Lock ne fait rien.

# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Caps Lock agit comme { $key }.

# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = une autre touche Ctrl

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Backspace

# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = La liste des dispositions de clavier est introuvable.

# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = Clavier

# Heading of the line in that card.
settings-keyboard-no-list-heading = La liste des dispositions de clavier n'est pas disponible

# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = Pour l'installer, lancez : sudo apt install xkb-data

# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
        [one] Une touche ou un bouton est modifié.
       *[other] { $n } touches et boutons sont modifiés.
    }

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = Disposition

# Heading of the layout line, and the name of its list.
settings-keyboard-layout = Disposition

# Heading of the variant line, and the name of its list.
settings-keyboard-variant = Variante

# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = Standard

# First choice in the list of second layouts: no second layout.
settings-keyboard-none = Aucune

# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = Basculer vers

# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = Utilisée maintenant

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Caps Lock

# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = Une autre touche Ctrl

# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape

# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Backspace

# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = Rien

# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = Touche Caps Lock

# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = Bouton clavier de l'anneau
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = Bouton clavier de la barre

# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = Autres touches

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = Un programme ne peut pas le modifier.

# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = Appuyez sur la touche ou le bouton de souris à changer.

# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = Aucune touche pressée, rien n'a été ajouté.

# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = Écrivez la touche à utiliser à la place, par exemple Escape ou Ctrl+C, ou écrivez Nothing.

# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = Trindle n'a pas pu savoir de quelle touche il s'agissait. Choisissez plutôt la touche dans la liste.

# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = Tous les claviers et souris

# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = Remplacé par une modification plus bas

# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = Modifier { $key } sur

# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = Changer { $key } en

# Name of the bin button that takes a change away.
settings-keyboard-take-away = Retirer la modification

# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = La ligne { $n } a été ignorée : { $why }

# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = Impossible de lire les touches modifiées

# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = Les touches fonctionnent normalement tant que Trindle ne peut pas lire les modifications. { $why }

# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = Touche ou bouton

# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = Appuyer sur une touche ou un bouton

# Heading of the line for changing a key or button.
settings-keyboard-keys-add = Modifier une touche

# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = { $key } est déjà modifié.

# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = Touches et boutons

# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = Toute touche ou tout bouton de souris peut faire autre chose. Il peut devenir une autre touche ou un autre bouton, des touches pressées ensemble comme Ctrl+C, ou des touches pressées l'une après l'autre comme H, I. Il peut aussi ne rien faire, ou faire une chose en appui court et une autre en appui long, par exemple Escape en appui court et Ctrl en appui long. Cela fonctionne partout, dès l'écran de connexion. Ctrl, Alt et une touche F ouvrent toujours une console texte, et y taper trindle-settings --keys default remet toutes les touches par défaut.

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = Échanger Ctrl et Caps Lock

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Caps Lock : appui court sur Escape, appui maintenu sur Ctrl

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = Échanger Escape et Caps Lock

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = Échanger Alt et Super, comme sur un clavier Mac

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = Les boutons latéraux de la souris copient et collent

# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
# SAFETY: needs a human review before it ships
settings-keyboard-made-switch = Faire confiance à { $name }

# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = Aucun pour le moment

# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = Appareils créés par des programmes

# Words behind the i of that card.
settings-keyboard-made-about = Les outils de remappage et les lanceurs de jeux peuvent créer leur propre clavier ou souris. Leurs touches et clics peuvent écrire et jouer, mais ne peuvent pas appuyer sur les boutons protégés, comme Éteindre ou Autoriser, ni répondre à une question destinée à la personne devant l'ordinateur. En activer un lui permet d'appuyer aussi sur les boutons protégés. Les questions qui demandent un mot de passe ou l'accord d'un téléphone n'acceptent toujours que le clavier, la souris ou le pavé tactile de l'ordinateur, filaire ou Bluetooth.

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = Manette { $vendor }:{ $product }

# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $name } sur { $title }

# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = Actions de { $title }

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = Échanger A et B

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = Échanger X et Y

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = Inverser le stick droit

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = Raccourcis des modules

# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } n'est pas utilisé : { $why }

# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = Touches pour { $label }

# Title of the mouse card.
settings-keyboard-mouse-title = Souris

# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = Vitesse du pointeur

# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = Vitesse de défilement

# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = Défilement naturel

# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = Gaucher

# Heading and switch name for the clicking helper.
settings-keyboard-clicker = Aide au clic

# Title of the touchpad card.
settings-keyboard-touchpad-title = Pavé tactile

# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = Toucher pour cliquer
settings-keyboard-tap-drag = Glisser après un tapotement

# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = Désactivé pendant la saisie

# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = Plus lent

# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = Normal

# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = Plus rapide

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = Ports USB

# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } Trindle n'a pas non plus pu annuler la modification : { $undo }
settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = Moins
settings-keyboard-key-equals = Égal
settings-keyboard-key-backspace = Retour arrière
settings-keyboard-key-tab = Tab
settings-keyboard-key-left-bracket = Crochet gauche
settings-keyboard-key-right-bracket = Crochet droit
settings-keyboard-key-enter = Entrée
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = Point-virgule
settings-keyboard-key-apostrophe = Apostrophe
settings-keyboard-key-grave = Accent grave
settings-keyboard-key-shift = Shift
settings-keyboard-key-backslash = Barre oblique inverse
settings-keyboard-key-comma = Virgule
settings-keyboard-key-full-stop = Point
settings-keyboard-key-slash = Barre oblique
settings-keyboard-key-right-shift = Shift droit
settings-keyboard-key-keypad-star = Étoile du pavé numérique
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = Espace
settings-keyboard-key-caps-lock = Caps Lock
settings-keyboard-key-num-lock = Num Lock
settings-keyboard-key-scroll-lock = Scroll Lock
settings-keyboard-key-keypad-minus = Moins du pavé numérique
settings-keyboard-key-keypad-plus = Plus du pavé numérique
settings-keyboard-key-keypad-full-stop = Point du pavé numérique
settings-keyboard-key-extra-backslash = Barre oblique inverse supplémentaire
settings-keyboard-key-keypad-enter = Entrée du pavé numérique
settings-keyboard-key-right-ctrl = Ctrl droit
settings-keyboard-key-keypad-slash = Barre oblique du pavé numérique
settings-keyboard-key-print-screen = Print Screen
settings-keyboard-key-right-alt = Alt droit
settings-keyboard-key-home = Début
settings-keyboard-key-up = Flèche haut
settings-keyboard-key-page-up = Page Up
settings-keyboard-key-left = Flèche gauche
settings-keyboard-key-right = Flèche droite
settings-keyboard-key-end = Fin
settings-keyboard-key-down = Flèche bas
settings-keyboard-key-page-down = Page Down
settings-keyboard-key-insert = Insertion
settings-keyboard-key-delete = Suppr
settings-keyboard-key-mute = Muet
settings-keyboard-key-volume-down = Baisser le volume
settings-keyboard-key-volume-up = Monter le volume
settings-keyboard-key-power = Alimentation
settings-keyboard-key-keypad-equals = Égal du pavé numérique
settings-keyboard-key-pause = Pause
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = Super droit
settings-keyboard-key-menu = Menu
settings-keyboard-key-stop = Stop
settings-keyboard-key-undo = Annuler
settings-keyboard-key-copy = Copier
settings-keyboard-key-paste = Coller
settings-keyboard-key-find = Rechercher
settings-keyboard-key-cut = Couper
settings-keyboard-key-help = Aide
settings-keyboard-key-calculator = Calculatrice
settings-keyboard-key-sleep = Veille
settings-keyboard-key-mail = Courrier
settings-keyboard-key-back = Précédent
settings-keyboard-key-forward = Suivant
settings-keyboard-key-next-track = Piste suivante
settings-keyboard-key-play-pause = Lecture ou pause
settings-keyboard-key-previous-track = Piste précédente
settings-keyboard-key-stop-playing = Arrêter la lecture
settings-keyboard-key-home-page = Page d'accueil
settings-keyboard-key-brightness-down = Baisser la luminosité
settings-keyboard-key-brightness-up = Monter la luminosité
settings-keyboard-key-left-click = Clic gauche
settings-keyboard-key-right-click = Clic droit
settings-keyboard-key-middle-click = Clic du milieu
settings-keyboard-key-back-button = Bouton précédent
settings-keyboard-key-forward-button = Bouton suivant
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = Pavé numérique { $digit }
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = Bouton { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = Touche { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = { $tap } en appui court, { $hold } en appui long
# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = Captures d'écran, rapports et raccourcis

# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = Faire une capture d'écran

# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = Afficher les raccourcis

# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = Faire une capture d'écran maintenant

# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = Afficher la liste maintenant

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = Redémarrer le bureau

# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = Redémarrer l'anneau et les éléments d'aide
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = Redémarrer la barre et les éléments d'aide

# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = Tout redémarrer

# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = Touches pour { $label }

# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = Redémarrer maintenant, sans fermer les fenêtres

# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = Tout redémarrer. Demande d'abord confirmation.

# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = Redémarré

# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = Un autre raccourci utilise déjà { $keys }.

# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = Impossible d'enregistrer. { $why }

# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = Signaler un problème ou donner un avis

# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = Signaler un problème ou donner un avis maintenant

# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = Impossible d'enregistrer la modification, car les touches modifiées sont illisibles. Rien n'a été changé.
