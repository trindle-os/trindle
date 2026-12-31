# machine translated (German), not yet reviewed by a person.

# Title of the low battery warning card, and the line under Charging when the charger goes in.
ring-battery-at = Akku bei { $pct } %

# Line under the low battery warning's title.
ring-battery-plug-in = Schließe bald das Ladegerät an.

# Title of the card that shows for a few seconds when the charger goes in.
ring-battery-charging = Wird geladen

# Title of the card that shows for a few seconds when the charger comes out.
ring-battery-unplugged = Ladegerät getrennt

# Line under the title when the charger comes out.
ring-battery-running = Läuft mit Akku, bei { $pct } %

# Choice on the snooze page of a notification circle (how long to put it off).
ring-snooze-10-minutes = 10 Minuten

# Choice on the snooze page of a notification circle.
ring-snooze-1-hour = 1 Stunde

# Choice on the snooze page of a notification circle.
ring-snooze-6-hours = 6 Stunden

# Choice on the snooze page of a notification circle.
ring-snooze-next-morning = Nächster Morgen

# Tip and screen reader name of the snooze choice for ten minutes.
ring-snooze-for-10-minutes = 10 Minuten schlummern

# Tip and screen reader name of the snooze choice for an hour.
ring-snooze-for-1-hour = 1 Stunde schlummern

# Tip and screen reader name of the snooze choice for six hours.
ring-snooze-for-6-hours = 6 Stunden schlummern

# Tip and screen reader name of the snooze choice for the next morning.
ring-snooze-for-next-morning = Bis zum Morgen schlummern

# Tip of the button on the snooze page that goes back to the notification's message.
ring-act-back = Zurück zur Nachricht

# Tip of the pin button when the notification is already pinned.
ring-act-unpin = Lösen

# Tip of the pin button on a notification circle: keeps it until closed.
ring-act-pin = Anheften

# Tip of the button on a notification circle that opens the snooze choices.
ring-act-snooze = Schlummern

# Tip of the button on the stack of notification circles that clears them all.
ring-act-clear-all = Alle entfernen

# Tip of the copy button for a moment after the message was copied.
ring-act-copied = Kopiert

# Tip of the button on a notification circle that copies its message.
ring-act-copy = Nachricht kopieren

# Line under the title of the notice that says one of Trindle's programs crashed.
ring-crash-click = Klicken, um die Details für einen Assistenten zu kopieren.

# Name of Trindle's own main program in the crash notice.
ring-crash-trindle = Trindle

# Name of the desktop part in the crash notice.
ring-crash-desktop = Der Desktop von Trindle

# Name of the login screen in the crash notice.
ring-crash-greeter = Der Anmeldebildschirm von Trindle

# Name of the lock screen in the crash notice.
ring-crash-lock = Der Sperrbildschirm von Trindle

# Name of Settings in the crash notice.
ring-crash-settings = Trindle Einstellungen

# Name of Apps in the crash notice.
ring-crash-apps = Die Apps von Trindle

# Name of any other Trindle program in the crash notice; the name is the program's own, with spaces for dashes.
ring-crash-other = Trindle { $name }

# Title of the notice that says a program crashed.
ring-crash-stopped = { $name } wurde unerwartet beendet

# Notice when a drive's button was pressed and the drive has gone.
ring-drive-gone = Dieses Laufwerk ist nicht mehr da

# Title of the notice when a drive could not be opened; the reason follows under it.
ring-drive-not-opened = { $name } konnte nicht geöffnet werden

# Choice for what closing the laptop lid does: sleep.
ring-lid-sleep = Ruhezustand

# Choice for what closing the laptop lid does: hibernate.
ring-lid-hibernate = Tiefschlaf

# Choice for what closing the laptop lid does: lock the screen.
ring-lid-lock = Bildschirm sperren

# Choice for what closing the laptop lid does: nothing.
ring-lid-nothing = Nichts

# Choice for what closing the laptop lid does: shut down.
ring-lid-shut-down = Herunterfahren

# Reason the system lists beside Trindle's hold on the lid switch (shown by tools that list what stops sleep).
ring-lid-reason = Was beim Schließen des Deckels passiert, unter Einstellungen, Energie wählen.

# Screen reader name of the magnifier's glass.
ring-magnify-name = Lupe

# Tip of the lit button that puts the magnifier away.
ring-magnify-stop = Vergrößerung beenden

# Tip of the microphone button, in the ring and in the bar's menu, that turns the microphone off for every program.
ring-mic-off-tip = Stummschalten

# Tip of the same button while the microphone is off; pressing it turns the microphone back on.
ring-mic-on-tip = Stummschaltung aufheben

# Line in the ring when something other than the person pressed the microphone switch on.
ring-mic-own-press = Mikrofon mit der eigenen Maus oder Tastatur des Computers wieder einschalten.

# Line in the ring when the microphone switch could not be changed; the reason follows.
ring-mic-not-changed = Trindle konnte den Mikrofonschalter nicht ändern: { $why }

# Notice when a notification was clicked and no program could be found for it.
ring-goes-no-program = Kein Programm gefunden

# Notice when a notification was clicked and it was sent by a program Trindle cannot open.
ring-goes-other-program = Von einem anderen Programm gesendet

# Notice when the program for a clicked notification could not be started.
ring-goes-not-started = Konnte nicht gestartet werden

# Notice after a click on a crash notification: its details were copied for an assistant.
ring-notes-copied = Für einen Assistenten kopiert

# Screen reader name of a notification circle.
ring-notes-name = Benachrichtigung

# Said when a pinned notification has been held long enough and now follows the pointer.
ring-notes-moving = Du bewegst die Benachrichtigung. Lass los, um sie abzulegen, oder drücke Esc, um sie zurückzulegen.

# Said when a pinned notification has been dropped or moved by keys.
ring-notes-moved = Verschoben

# Said when Escape put a held notification back.
ring-notes-put-back = Verschieben abgebrochen

# Shown in a notification that is not pinned when a key to move it is pressed.
ring-notes-pin-to-move = Zum Verschieben anheften

# Choice in Settings, Ring, for how long a notification circle stays.
ring-notify-seconds =
    { $n ->
        [one] { $n } Sekunde
       *[other] { $n } Sekunden
    }

# Choice in Settings, Ring: the notification circle stays until it is closed.
ring-notify-until-closed = Bis zum Schließen

# Time under a notification from yesterday.
ring-notify-yesterday = Gestern { $clock }

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-bottom-right = Unten rechts

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-bottom-left = Unten links

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-top-left = Oben links

# Choice in Settings, Ring, for where notification circles stack from.
ring-notify-top-right = Oben rechts

# Title of the notice when a plugin that asks for permissions has been given none.
ring-plugin-needs = { $name } braucht eine Berechtigung

# Line under the notice that a plugin needs permission: none of the permissions it asks for are given.
ring-plugin-cannot-work =
    { $asks ->
        [one] Kann noch nicht arbeiten. Die eine Berechtigung ist nicht erlaubt.
       *[other] Kann noch nicht arbeiten. Keine der { $asks } Berechtigungen ist erlaubt.
    }

# Said to a screen reader when a notification was copied; $said is what the circle said.
ring-copied-said = Kopiert. { $said }

# Title of the notice for ordinary programs that have just reached the network; the program names are under it, and Allow means this is fine.
ring-outside-network = Hat das Netzwerk erreicht

# Title of the notice for ordinary programs that have your files open; the program names are under it, and Allow means this is fine.
ring-outside-files = Hat Dateien geöffnet

# Under the title of those two notices: up to three program names, then how many more.
ring-outside-body =
    { $more ->
        [0] { $names }
        [one] { $names } und 1 weiteres
       *[other] { $names } und { $more } weitere
    }

# Said under the magnifier when the screen picture it took has the wrong size.
ring-magnify-wrong-size = Das Bild hatte die falsche Größe.

# Heading of the box that shows when updates installed by themselves need a restart to finish.
ring-restart-needed = Neustart erforderlich

# Line under that heading.
ring-restart-line = Updates wurden automatisch installiert. Ein Neustart schließt sie ab.

# Heading of the same box when one of them is a security fix to the kernel, the C library, systemd or OpenSSL.
ring-restart-critical = Kritisches Update

# Line under the critical heading.
ring-restart-critical-line = Updates wurden automatisch installiert. So bald wie möglich neu starten.

# The box's one button: closes it. There is no restart button, as programs may be open.
ring-restart-ok = OK

# Second line of the restart box after automatic updates: the next start asks for the disk password. On a disk still on the security chip's older way the update could not keep the next start for the chip's move; on a moved disk the update brought a new kernel or boot loader.
ring-restart-password = Der nächste Start fragt nach dem Festplattenpasswort.
ring-clicker-on = Klickhilfe ist an
ring-act-switch-off = Ausschalten
ring-act-keep = Behalten
