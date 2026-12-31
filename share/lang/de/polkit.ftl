
# machine translated (German), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = Administratorpasswort

# Under the heading: whose password the box is for; the person's name comes in.
# SAFETY: needs a human review before it ships
polkit-password-for = Passwort für { $user }

# Button that lets the step go ahead once the password is typed.
# SAFETY: needs a human review before it ships
polkit-allow = Erlauben

# Button that stops the step and closes the question.
# SAFETY: needs a human review before it ships
polkit-cancel = Abbrechen

# Said when the password typed is not accepted, and the question is asked again.
# SAFETY: needs a human review before it ships
polkit-not-accepted = Falsches Passwort. Versuche es noch einmal.

# Name a screen reader speaks for the password question window.
polkit-spoken = Passwort

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] Eine weitere Anfrage wartet.
       *[other] { $n } weitere Anfragen warten.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Laufwerke braucht das Passwort eines Administrators, um vor dem Platzschaffen einen Schnappschuss zu erstellen.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Laufwerke braucht das Passwort eines Administrators, um die Auslagerungsdatei beim Platzschaffen auszuschalten.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Laufwerke braucht das Passwort eines Administrators, um die Auslagerungsdatei wieder einzuschalten.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = Automatische Updates einschalten

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = Automatische Updates ausschalten

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = Person { $name } hinzufügen
polkit-step-password = Passwort von { $name } ändern
polkit-step-admin-on = { $name } zum Administrator machen
polkit-step-admin-off = Administratorrechte von { $name } entziehen
polkit-step-delete = Person { $name } und ihre Dateien löschen
polkit-step-face = Bild von { $name } ändern
polkit-step-face-remove = Bild von { $name } entfernen
polkit-step-hands-clicker = Klickhilfe bei der Anmeldung eingeschaltet lassen
polkit-step-hands-plugin = Auswahl für Maus und Tastatur für { $name } behalten
polkit-step-chip-reseal = Datenträgerentsperrung per Chip erneuern
polkit-step-locale = Sprache { $name } hinzufügen
polkit-step-locale-remove = Sprache { $name } entfernen
polkit-step-hostname = Computer in { $name } umbenennen
polkit-step-apt-refresh = Nach Debian-Updates suchen
polkit-step-apt-upgrade = Debian-Pakete und Trindle aktualisieren
polkit-step-apt-upgrade-named =
    { $count ->
        [one] Debian-Paket { $names } und Trindle aktualisieren
       *[other] { $count } Debian-Pakete und Trindle aktualisieren: { $names }
    }
polkit-step-apt-upgrade-debian = Debian-Pakete aktualisieren
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Debian-Paket { $names } aktualisieren
       *[other] { $count } Debian-Pakete aktualisieren: { $names }
    }
polkit-step-apt-upgrade-trindle = Trindle aktualisieren
polkit-step-source-add = { $name } installieren
polkit-step-source-custom = Softwarequelle { $name } hinzufügen
polkit-step-source-remove = { $name } entfernen
polkit-step-charge-limit-on = Laden auf 80 % begrenzen
polkit-step-charge-limit-off = Laden bis 100 % erlauben
polkit-step-boot-menu-shown = Startmenü anzeigen
polkit-step-boot-menu-hidden = Startmenü ausblenden
polkit-step-update-checks-on = Update-Prüfungen einschalten
polkit-step-update-checks-off = Update-Prüfungen ausschalten
polkit-step-security-updates-on = Automatische Sicherheitsupdates einschalten
polkit-step-security-updates-off = Automatische Sicherheitsupdates ausschalten
polkit-step-radio-wifi = WLAN einschalten
polkit-step-radio-bluetooth = Bluetooth einschalten
polkit-step-bluetooth-off = Bluetooth ausschalten
polkit-step-bluetooth-hide = Computer vor anderen Geräten verbergen
polkit-step-firewall-sharing-on = Anderen Computern Zugriff auf freigegebene Ordner erlauben
polkit-step-firewall-sharing-off = Zugriff anderer Computer auf freigegebene Ordner stoppen
polkit-step-firewall-on = Firewall einschalten
polkit-step-firewall-off = Firewall ausschalten
polkit-step-firewall-plugin = Firewall-Ports für Plugin { $name } öffnen
polkit-step-firewall-plugin-close = Firewall-Ports von Plugin { $name } schließen
polkit-step-firewall-port-open = Firewall-Port { $name } öffnen
polkit-step-firewall-port-close = Firewall-Port { $name } schließen
polkit-step-firmware-update = Firmware aktualisieren
polkit-step-firmware-update-named = Firmware von { $names } aktualisieren
polkit-step-tailscale-on = Tailscale einschalten
polkit-step-tailscale-off = Tailscale ausschalten
polkit-step-remove = { $name } entfernen
polkit-step-install = { $name } installieren
polkit-step-flatpak-on = Flatpak installieren
polkit-step-flatpak-off = Flatpak und seine Apps entfernen
polkit-step-wifi-driver-install = WLAN-Treiber installieren
polkit-step-dns-on = Privates DNS einschalten
polkit-step-dns-off = Privates DNS ausschalten
polkit-step-dns-allow = { $name } nie blockieren
polkit-step-dns-block = { $name } wieder blockieren
polkit-step-dns-provider = { $name } für privates DNS verwenden
polkit-step-plugin-catalogue-restart = Plugin-Katalog neu starten
polkit-step-snapshot-create = Schnappschuss erstellen
polkit-step-snapshot-delete = Schnappschuss { $name } löschen
polkit-step-snapshot-restore = Schnappschuss { $name } wiederherstellen
polkit-step-snapshot-forget = Nach Wiederherstellung behaltenes System löschen
polkit-step-zram-on = Komprimierten Speicher einschalten
polkit-step-zram-off = Komprimierten Speicher ausschalten
polkit-step-home-snapshots-on = Schnappschüsse des Home-Ordners einschalten
polkit-step-home-snapshots-off = Schnappschüsse des Home-Ordners ausschalten
polkit-step-home-snapshots-keep = Aufbewahrungsdauer der Home-Schnappschüsse ändern
polkit-step-home-snapshots-clear = Alle Schnappschüsse des Home-Ordners löschen
polkit-step-split-lock-on = Drosselung bei Split Lock einschalten
polkit-step-split-lock-off = Drosselung bei Split Lock ausschalten
polkit-step-games-drive = Laufwerk für Spiele verwenden
polkit-step-games-drive-forget = Laufwerk nicht mehr für Spiele verwenden
polkit-step-voice-install = Voice installieren
polkit-step-voice-remove = Voice entfernen
polkit-step-voice-tools-remove = Voice-Werkzeuge entfernen
polkit-step-mount = Freigabe { $name } einbinden
polkit-step-unmount = Freigabe { $name } trennen
polkit-step-unmount-all = Alle Freigaben trennen
polkit-step-sharing-setup = Ordnerfreigabe einrichten
polkit-step-sharing-password = Freigabepasswort ändern
polkit-step-read-only-on = Systemschutz einschalten
polkit-step-read-only-off = Systemschutz ausschalten
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Systemeinstellungen ändern
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } und { $n } weitere
## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = { $name } als Administrator ausführen
# The live system's installer asking for the password.
polkit-run-installer = Trindle installieren
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = Plugin { $name } als Administrator ausführen
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (angefordert von { $asker })
# When only the program that asked is known.
polkit-asked-only-by = Administratorzugriff für { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = { $name } automatisch anmelden

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = { $name } nicht mehr automatisch anmelden

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Datenträgerentsperrung auf den Chip umstellen

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Datenträgerpasswort festlegen

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Handy-Code anzeigen
polkit-step-chip-repair = Startdateien reparieren
polkit-step-smb-new = Freigegebenen Ordner auf einem noch nie verwendeten Computer öffnen
polkit-step-smb-outside = Freigegebenen Ordner außerhalb des lokalen Netzwerks öffnen
polkit-step-hands-clicker-off = Klickhilfe ausschalten
polkit-step-hands-plugin-drop = Auswahl für Maus und Tastatur für { $name } entfernen

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = Vorlesen einschalten
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = Bildschirmtastatur einschalten
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = { $name } als echte Tastatur oder Maus behandeln
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = { $name } koppeln
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Tastatur { $name } koppeln
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Maus { $name } koppeln
polkit-ask-forget = { $name } entfernen
polkit-pair-code = Auf der Tastatur eintippen, dann Enter drücken
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = Computer für andere Geräte sichtbar machen
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = { $name } Tastatur, Maus und Zwischenablage steuern lassen
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = { $name } Maus und Tastatur mit einem anderen Computer teilen lassen
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = { $name } mit KI-Programmen teilen
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = Passwort
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = Kein Passwort eingegeben
