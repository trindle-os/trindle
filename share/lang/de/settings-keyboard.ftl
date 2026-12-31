
# machine translated (German), not yet reviewed by a person.

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = Tastatur und Maus

# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = layout sprache tippen feststelltaste bildschirmtastatur schaltfläche ring maus touchpad trackpad zeiger geschwindigkeit tippen klicken scrollen rad langsamer schneller natürlich linkshändig plugin tastenkürzel tasten umbelegen ändern tauschen ctrl escape super alt mac seitentasten angetippt gehalten von programmen erstellt keyd

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = Du tippst in { $layout }.

# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = Alt und Umschalt wechseln zu { $layout }.

# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Die Feststelltaste tut nichts.

# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Die Feststelltaste wirkt als { $key }.

# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = ein zweites Ctrl

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Backspace

# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = Die Liste der Tastaturlayouts fehlt.

# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = Tastatur

# Heading of the line in that card.
settings-keyboard-no-list-heading = Die Liste der Tastaturlayouts ist nicht verfügbar

# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = Installiere sie mit: sudo apt install xkb-data

# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
        [one] Eine Taste oder Schaltfläche ist geändert.
       *[other] { $n } Tasten und Schaltflächen sind geändert.
    }

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = Layout

# Heading of the layout line, and the name of its list.
settings-keyboard-layout = Layout

# Heading of the variant line, and the name of its list.
settings-keyboard-variant = Variante

# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = Standard

# First choice in the list of second layouts: no second layout.
settings-keyboard-none = Keine

# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = Wechseln zu

# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = Gerade in Benutzung

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Feststelltaste

# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = Ein zweites Ctrl

# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape

# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Backspace

# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = Nichts

# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = Feststelltaste

# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = Tastaturknopf im Ring
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = Tastaturknopf in der Leiste

# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = Andere Tasten

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = Ein Programm kann das nicht ändern.

# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = Drücke die Taste oder Maustaste, die geändert werden soll.

# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = Keine Taste gedrückt, daher nichts hinzugefügt.

# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = Gib die Taste ein, die stattdessen gelten soll, zum Beispiel Escape oder Ctrl+C, oder gib Nothing ein.

# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = Trindle konnte nicht erkennen, welche Taste das war. Wähle die Taste stattdessen aus der Liste.

# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = Jede Tastatur und Maus

# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = Durch eine Änderung unten ersetzt

# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = { $key } ändern auf

# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = { $key } ändern in

# Name of the bin button that takes a change away.
settings-keyboard-take-away = Änderung entfernen

# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = Zeile { $n } wurde ignoriert: { $why }

# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = Die geänderten Tasten konnten nicht gelesen werden

# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = Tasten funktionieren wie gewohnt, bis Trindle die Änderungen lesen kann. { $why }

# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = Taste oder Schaltfläche

# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = Taste oder Schaltfläche drücken

# Heading of the line for changing a key or button.
settings-keyboard-keys-add = Taste ändern

# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = { $key } ist bereits geändert.

# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = Tasten und Schaltflächen

# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = Jede Taste und jede Maustaste kann etwas anderes tun. Sie kann zu einer anderen Taste oder Schaltfläche werden, zu zusammen gedrückten Tasten wie Ctrl+C oder zu nacheinander gedrückten Tasten wie H, I. Sie kann auch nichts tun oder beim Antippen etwas anderes tun als beim Halten, zum Beispiel Escape beim Antippen und Ctrl beim Halten. Das funktioniert überall, schon ab dem Anmeldebildschirm. Ctrl, Alt und eine F-Taste öffnen immer eine Textkonsole, und die Eingabe von trindle-settings --keys default dort setzt jede Taste zurück.

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = Ctrl und Feststelltaste tauschen

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Feststelltaste: antippen für Escape, halten für Ctrl

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = Escape und Feststelltaste tauschen

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = Alt und Super tauschen, wie bei einer Mac-Tastatur

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = Die Seitentasten der Maus kopieren und einfügen

# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
# SAFETY: needs a human review before it ships
settings-keyboard-made-switch = { $name } vertrauen

# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = Bisher keine

# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = Von Programmen erstellte Geräte

# Words behind the i of that card.
settings-keyboard-made-about = Programme zum Umbelegen und Spielestarter können eine eigene Tastatur oder Maus erstellen. Deren Tasten und Klicks können tippen und spielen, aber keine geschützten Schaltflächen wie Herunterfahren oder Erlauben drücken und keine Frage beantworten, die für die Person am Computer gedacht ist. Eine einschalten, damit sie auch geschützte Schaltflächen drücken kann. Fragen, die ein Passwort oder die Zustimmung eines Telefons verlangen, nehmen weiterhin nur die eigene Tastatur, Maus oder das Touchpad des Computers an, mit Kabel oder über Bluetooth.

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = Controller { $vendor }:{ $product }

# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $name } auf { $title }

# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = Aktionen von { $title }

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = A und B tauschen

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = X und Y tauschen

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = Rechten Stick umkehren

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = Plugin-Tastenkürzel

# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } wird nicht verwendet: { $why }

# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = Tasten für { $label }

# Title of the mouse card.
settings-keyboard-mouse-title = Maus

# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = Zeigergeschwindigkeit

# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = Scrollgeschwindigkeit

# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = Natürliches Scrollen

# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = Linkshändig

# Heading and switch name for the clicking helper.
settings-keyboard-clicker = Klickhilfe

# Title of the touchpad card.
settings-keyboard-touchpad-title = Touchpad

# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = Tippen zum Klicken
settings-keyboard-tap-drag = Ziehen nach Antippen

# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = Aus beim Tippen

# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = Langsamer

# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = Normal

# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = Schneller

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = USB-Anschlüsse

# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } Trindle konnte auch die Änderung nicht rückgängig machen: { $undo }
settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = Minus
settings-keyboard-key-equals = Gleichheitszeichen
settings-keyboard-key-backspace = Rücktaste
settings-keyboard-key-tab = Tab
settings-keyboard-key-left-bracket = Linke eckige Klammer
settings-keyboard-key-right-bracket = Rechte eckige Klammer
settings-keyboard-key-enter = Enter
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = Semikolon
settings-keyboard-key-apostrophe = Apostroph
settings-keyboard-key-grave = Gravis
settings-keyboard-key-shift = Shift
settings-keyboard-key-backslash = Backslash
settings-keyboard-key-comma = Komma
settings-keyboard-key-full-stop = Punkt
settings-keyboard-key-slash = Schrägstrich
settings-keyboard-key-right-shift = Rechte Shift
settings-keyboard-key-keypad-star = Ziffernblock Stern
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = Leertaste
settings-keyboard-key-caps-lock = Feststelltaste
settings-keyboard-key-num-lock = Num Lock
settings-keyboard-key-scroll-lock = Rollen
settings-keyboard-key-keypad-minus = Ziffernblock Minus
settings-keyboard-key-keypad-plus = Ziffernblock Plus
settings-keyboard-key-keypad-full-stop = Ziffernblock Punkt
settings-keyboard-key-extra-backslash = Zusätzlicher Backslash
settings-keyboard-key-keypad-enter = Ziffernblock Enter
settings-keyboard-key-right-ctrl = Rechte Ctrl
settings-keyboard-key-keypad-slash = Ziffernblock Schrägstrich
settings-keyboard-key-print-screen = Druck
settings-keyboard-key-right-alt = Rechte Alt
settings-keyboard-key-home = Pos1
settings-keyboard-key-up = Pfeil nach oben
settings-keyboard-key-page-up = Bild auf
settings-keyboard-key-left = Pfeil nach links
settings-keyboard-key-right = Pfeil nach rechts
settings-keyboard-key-end = Ende
settings-keyboard-key-down = Pfeil nach unten
settings-keyboard-key-page-down = Bild ab
settings-keyboard-key-insert = Einfg
settings-keyboard-key-delete = Entf
settings-keyboard-key-mute = Stumm
settings-keyboard-key-volume-down = Leiser
settings-keyboard-key-volume-up = Lauter
settings-keyboard-key-power = Ein/Aus
settings-keyboard-key-keypad-equals = Ziffernblock Gleich
settings-keyboard-key-pause = Pause
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = Rechte Super
settings-keyboard-key-menu = Menü
settings-keyboard-key-stop = Stopp
settings-keyboard-key-undo = Rückgängig
settings-keyboard-key-copy = Kopieren
settings-keyboard-key-paste = Einfügen
settings-keyboard-key-find = Suchen
settings-keyboard-key-cut = Ausschneiden
settings-keyboard-key-help = Hilfe
settings-keyboard-key-calculator = Rechner
settings-keyboard-key-sleep = Ruhezustand
settings-keyboard-key-mail = E-Mail
settings-keyboard-key-back = Zurück
settings-keyboard-key-forward = Vorwärts
settings-keyboard-key-next-track = Nächster Titel
settings-keyboard-key-play-pause = Wiedergabe oder Pause
settings-keyboard-key-previous-track = Vorheriger Titel
settings-keyboard-key-stop-playing = Wiedergabe stoppen
settings-keyboard-key-home-page = Startseite
settings-keyboard-key-brightness-down = Dunkler
settings-keyboard-key-brightness-up = Heller
settings-keyboard-key-left-click = Linksklick
settings-keyboard-key-right-click = Rechtsklick
settings-keyboard-key-middle-click = Mittelklick
settings-keyboard-key-back-button = Zurück-Taste
settings-keyboard-key-forward-button = Vorwärts-Taste
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = Ziffernblock { $digit }
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = Taste { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = Taste { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = { $tap } beim Antippen, { $hold } beim Halten
# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = Bildschirmfotos, Berichte und Tastenkürzel

# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = Bildschirmfoto aufnehmen

# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = Tastenkürzel zeigen

# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = Jetzt ein Bildschirmfoto aufnehmen

# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = Die Liste jetzt zeigen

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = Die Arbeitsoberfläche neu starten

# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = Den Ring und die Hilfsprogramme neu starten
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = Die Leiste und die Hilfsprogramme neu starten

# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = Alles neu starten

# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = Tasten für { $label }

# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = Jetzt neu starten, offene Fenster bleiben

# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = Erst nachfragen, dann alles neu starten

# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = Neu gestartet

# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = Ein anderes Tastenkürzel verwendet { $keys } schon.

# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = Nicht gespeichert. { $why }

# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = Problem melden oder Feedback geben

# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = Jetzt Problem melden oder Feedback geben

# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = Änderung nicht gespeichert, da die geänderten Tasten nicht lesbar waren. Nichts wurde geändert.
