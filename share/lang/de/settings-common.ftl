
# machine translated (German), not yet reviewed by a person.

# Said beside a line once its change is saved.
settings-common-saved = Gespeichert

# Said beside a button that worked, when nothing more is known.
settings-common-done = Erledigt

# Words that only say "that worked", in lower case and separated by bars. A line saying one of them under a control that has already moved is left out, as the glow says it. Translate each word, and keep the bars.
settings-common-quiet-words = gespeichert|erledigt|jetzt in Benutzung|geändert|gesetzt|übernommen|hinzugefügt|freigegeben|entfernt|abgelegt|installiert|aktualisiert|beigetreten|kopiert|jetzt Standard|abgespielt|gesendet|verbunden|verbindet|an|aus|hält bei 80 % an|lädt voll|startet bei der Anmeldung|behalten, startet aber nicht|auf dem neuesten Stand

# Said beside a button that failed, when nothing more is known.
settings-common-not-done = Nicht erledigt

# Tip of the information button at the top of every Settings page.
settings-common-about-page = Über die Seite

# Tip of the information button on a card: { $name } is the card's heading as it is written.
settings-common-about-card = Über { $name }

# Heading of the question when a name is already taken: { $name } is the name.
settings-common-already-there = { $name } ist bereits vorhanden

# Under the question when more of the same kind wait: how many more.
settings-common-same-for-rest-more =
    { $n ->
        [one] Auf den Rest anwenden ({ $n } weiteres)
       *[other] Auf den Rest anwenden ({ $n } weitere)
    }

# Label of the switch that answers the same way for all that wait.
settings-common-same-for-rest = Auf den Rest anwenden

# Tip of the button that keeps the one already there.
settings-common-skip = Vorhandenes behalten

# Button that replaces the one already there.
# SAFETY: needs a human review before it ships
settings-common-replace = Ersetzen

# Spoken name of the Replace button.
# SAFETY: needs a human review before it ships
settings-common-replace-spoken = Das Vorhandene durch das Neue ersetzen

# Heading of the line that shows the new one, in the question about a name already taken.
settings-common-being-brought = Das Neue

# Heading of the line that shows the one already there.
settings-common-already-line = Das bereits Vorhandene

# Heading of the line with the Skip and Replace buttons.
# SAFETY: needs a human review before it ships
settings-common-replace-question = Das bereits Vorhandene ersetzen?

# At the foot of the window while a change is on trial: how many seconds are left.
settings-common-goes-back =
    { $left ->
        [one] Rückgängig in { $left } Sekunde.
       *[other] Rückgängig in { $left } Sekunden.
    }

# At the foot of the window while a change is on trial: the seconds left, then { $more } such as what Escape does.
settings-common-goes-back-more =
    { $left ->
        [one] Rückgängig in { $left } Sekunde. { $more }
       *[other] Rückgängig in { $left } Sekunden. { $more }
    }

# Button at the foot of the window that undoes the change on trial.
settings-common-go-back-now = Jetzt rückgängig machen

# Button at the foot of the window that keeps the change on trial.
settings-common-keep = Behalten

# Heading of the line shown when a page needs a program that is not installed: { $what } is its name.
settings-common-not-available = { $what } ist nicht verfügbar

# Under that heading: { $package } is the name of the package to install.
settings-common-install-with = Installiere es mit: sudo apt install { $package }

# Red words when a web page could not be opened.
settings-common-no-browser = Trindle konnte die Webseite nicht öffnen, weil sich kein Webbrowser starten ließ.

# Red words when one of Trindle's programs could not be opened: { $name } is its name.
settings-common-could-not-open = { $name } konnte nicht geöffnet werden.

# Red words when a change could not be kept and nothing more is known.
settings-common-not-saved = Es konnte nicht gespeichert werden.

# Red words when an action needs the system's message bus and there is none.
settings-common-no-system-bus = Trindle konnte das nicht erledigen, weil ein Teil des Systems nicht antwortet. Starte den Computer neu und versuche es dann erneut.

# Red words when an action needs this login's message bus and there is none.
settings-common-no-session-bus = Das ging nicht, weil ein Teil der Anmeldung nicht antwortet. Ab- und wieder anmelden, dann erneut versuchen.

# Red words when the window for choosing a file or folder could not be opened.
settings-common-no-chooser = Trindle konnte das Fenster zum Auswählen einer Datei oder eines Ordners nicht öffnen. Melde dich ab und wieder an und versuche es dann erneut.

# Cause given in red words after an action failed: the disk is full.
settings-common-why-full = Der Datenträger ist voll.

# Cause given in red words after an action failed: the disk is read only.
settings-common-why-read-only = Trindle kann gerade nicht auf den Datenträger schreiben.

# Cause given in red words after an action failed: the part of the system that does it is not running.
settings-common-why-not-running = Der zuständige Dienst läuft nicht.

# Cause given in red words after an action failed: no answer in time.
settings-common-why-slow = Die Antwort dauerte zu lange. Versuche es erneut.

# Cause given in red words after an action failed: the password was not given.
# SAFETY: needs a human review before it ships
settings-common-why-password = Es wurde kein Passwort eingegeben.

# Cause given in red words after an action failed: the account is not allowed.
settings-common-why-not-allowed = Das Konto darf das nicht.

# Cause given in red words after an action failed: something needed is missing.
settings-common-why-missing = Auf dem Computer fehlt etwas, das dafür nötig ist.

# Red words after an action failed: { $could_not } is what could not be done and { $cause } why.
settings-common-why-then = { $could_not } { $cause }

# A list of names ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-and = { $rest } und { $last }

# Word drawn in the middle of that picture.
settings-common-ring-name = Der Ring
# Word drawn in the middle of that picture.
# Shown instead of settings-common-ring-name when the desktop has the bar.
settings-common-ring-name-bar = Die Leiste

# Red words under the charge limit switch when the laptop's firmware door could not be opened; { $error } is the system's reason.
charge-no-firmware-door = Trindle konnte die Ladesteuerung des Laptops nicht erreichen: { $error }

# Red words under the charge limit switch when the laptop's firmware refused the limit.
charge-firmware-refused = Der Laptop hat die Ladegrenze nicht angenommen.

# Red words under the charge limit switch on a computer that cannot stop charging early.
charge-not-allowed = Der Computer erlaubt kein vorzeitiges Beenden des Ladens.

# Red words under the charge limit switch when a battery setting file could not be written; { $path } is the file and { $error } the system's reason.
charge-could-not-set = { $path } konnte nicht gesetzt werden: { $error }

# Heading of the note, shown by the welcome window and the ring, to someone trying Trindle in a virtual machine.
graphics-vm-title = Virtuelle Maschine

# Note to someone in a virtual machine that has 3D graphics; { $machine } is the machine's name.
graphics-vm-body-fast = Trindle läuft in { $machine }. Es funktioniert dort gut, aber eine virtuelle Maschine ist nie ganz so schnell und flüssig wie ein echter Computer. Beurteile die Geschwindigkeit daher bitte auf echter Hardware.

# Note to someone in a virtual machine without 3D graphics; { $machine } is the machine's name.
graphics-vm-body-slow = Trindle läuft in { $machine } ohne 3D-Grafik. Der Prozessor zeichnet alles, was sonst ein Grafikchip zeichnet, daher wirken Fenster, Videos und Webseiten langsamer als auf einem echten Computer, und Trindle lässt seine Animationen weg. Wenn der Host-Computer es kann, die 3D-Beschleunigung in den Anzeigeeinstellungen der virtuellen Maschine einschalten. Das macht einen großen Unterschied. Ein echter Computer ist nicht betroffen.
# Short note for the notification card, which cuts long words; { $machine } is the machine's name.
graphics-vm-notice-fast = Läuft in { $machine }. Eine virtuelle Maschine ist langsamer als ein echter Computer, daher die Geschwindigkeit auf echter Hardware beurteilen.
graphics-vm-notice-slow = Läuft in { $machine } ohne 3D-Grafik, daher langsamer. 3D-Beschleunigung in den Anzeigeeinstellungen der virtuellen Maschine einschalten.

# A list of choices ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-or = { $rest } oder { $last }
settings-common-desktop-only = Zum Ändern vom Desktop aus öffnen
