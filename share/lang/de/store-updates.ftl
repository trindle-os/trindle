
# machine translated (German), not yet reviewed by a person.

# Name of Debian's group of updates, on its row and in the headline.
store-upd-debian-name = Debian-Pakete

# On a row held back: the version it is held at, and the one that waits.
store-upd-held-version-waits = Zurückgehalten bei Version { $have }; { $waits }

# On a row held back: the one that waits.
store-upd-held-waits = Zurückgehalten; { $waits }

# On a thing held back with no update waiting: the version it is held at.
store-upd-held-version = Zurückgehalten bei Version { $have }

# On a thing held back with no update waiting.
store-upd-held = Zurückgehalten

# On the Held back card: the version a thing is held at, and nothing newer waits.
store-upd-held-version-nothing = Zurückgehalten bei Version { $have }. Es gibt noch nichts Neueres.

# On the Held back card: nothing newer waits.
store-upd-held-nothing = Zurückgehalten; noch nichts Neueres

# How many updates there are, as part of a line.
store-upd-count =
    { $n ->
        [one] 1 Update
       *[other] { $n } Updates
    }

# How many updates are ready, as the start of the headline.
store-upd-ready-count =
    { $n ->
        [one] 1 Update ist bereit
       *[other] { $n } Updates sind bereit
    }

# The headline: how many updates are ready, then how big they are in all.
store-upd-in-all = { $count }, insgesamt { $size }

# How many updates are held back, as part of a line.
store-upd-held-clause =
    { $n ->
        [one] 1 wird zurückgehalten
       *[other] { $n } werden zurückgehalten
    }

# A line with how many are held back added after a semicolon.
store-upd-with-held = { $text }; { $held }

# A line made into a sentence.
store-upd-sentence = { $text }.

# Two sentences one after the other.
store-upd-and-then = { $first } { $second }

# Added to the headline when firmware is among the updates.
store-upd-firmware-restart = Starte neu, um das Firmware-Update abzuschließen.

# Headline while the check runs.
store-upd-checking = Es wird nach Updates gesucht.

# Headline while one update goes in on its own; its name is given.
store-upd-updating-one = { $name } wird aktualisiert.

# Headline while all the updates go in.
store-upd-installing-all = Die Updates werden installiert.

# Headline when the updates are in and the computer must start again.
store-upd-restart = Starte den Computer neu, um die Installation der Updates abzuschließen.

# Added to the headline when what went in needs a restart.
store-upd-gone-in-restart = Starte neu, um die Installation abzuschließen.

# Added to the headline with no internet.
store-upd-no-more = Offline, daher kann Trindle nicht nach weiteren Updates suchen.

# Headline when nothing is ready (updates held back are added after it).
store-upd-none-ready = Keine Updates bereit

# Headline with nothing waiting and no internet to look with.
store-upd-nothing-known = Keine wartenden Updates bekannt. Offline, daher kann Trindle nicht nach weiteren suchen.

# Name of the apps in the headline's list of what could not be checked.
store-upd-name-apps = die Apps

# Name of Trindle and Debian in the headline's list of what could not be checked.
store-upd-name-system = Trindle und Debian

# Name of the firmware in the headline's list of what could not be checked.
store-upd-name-firmware = die Firmware

# Headline when some checks failed; the list of what was not checked is given.
store-upd-check-failed = Trindle konnte nicht nach Updates für { $names } suchen.

# Headline when everything is up to date.
store-upd-current = Alles ist auf dem neuesten Stand.

# Added to the headline when everything is up to date: when the last check was.
store-upd-last-checked = Zuletzt geprüft um { $time }.

# How a card stands with nothing known to wait and no internet.
store-upd-not-checked = Ohne Internet nicht prüfbar

# Red words under a card when a check took too long.
store-upd-too-long = Die Prüfung hat zu lange gedauert.

# Tip of the round button that checks again.
store-upd-check-again = Nach Updates suchen

# Main button while the check runs.
store-upd-checking-main = Wird geprüft

# Main button while the updates go in.
store-upd-installing-main = Wird installiert

# Main button that installs every update waiting.
store-upd-install-n =
    { $n ->
        [one] 1 Update installieren
       *[other] { $n } Updates installieren
    }

# Main button that restarts the computer.
# SAFETY: needs a human review before it ships
store-upd-restart-now = Jetzt neu starten
# Beside Restart now: the box that puts the restart off, then the ring's Updates button reminds. Its answers are the choices below.
store-upd-remind-later = Später erinnern
store-upd-remind-none = Keine
# In place of the Remind me later box once a time is saved, for the moment before the window closes itself.
store-upd-remind-set =
    { $n ->
        [one] Die Erinnerung kommt in 1 Stunde.
       *[other] Die Erinnerung kommt in { $n } Stunden.
    }
# Red words under the headline when the Remind me later time could not be saved; the reason follows.
store-upd-remind-not-saved = Die Erinnerung konnte nicht gespeichert werden: { $why }.
# One answer in the Remind me later box.
store-upd-remind-hours =
    { $n ->
        [one] In 1 Stunde
       *[other] In { $n } Stunden
    }

# Main button that checks for updates.
store-upd-check-for = Nach Updates suchen

# Tip of the round button that releases a thing held back.
store-upd-release = Updates für { $name } erlauben

# Tip of the round button that holds a thing's updates back.
store-upd-hold = { $name } zurückhalten

# A card's state while it is being checked.
store-upd-status-checking = Wird geprüft

# A card's state while its updates go in.
store-upd-status-installing = Wird installiert

# A card's state when its check failed; the reason follows.
store-upd-status-failed = Prüfung nicht möglich. { $why }

# A card's state: how many updates, and how big.
store-upd-status-size = { $count }, { $size }

# A card's state: how many updates, with some held back.
store-upd-status-held = { $text }; { $held } zurückgehalten

# A card's state when only held back updates are left.
store-upd-held-back-n = { $n } zurückgehalten

# A card's state when nothing waits.
store-upd-up-to-date = Aktuell

# On a row of the Updates page: where an app comes from and what it changes to.
store-upd-from-change = Von { $from }, { $change }

# On a row of the Updates page: where an app comes from.
store-upd-from = Von { $from }

# On a row: a part that apps share, and where it comes from.
store-upd-shared-part = Ein gemeinsamer Teil, von { $from }

# Heading of the Apps card.
store-upd-card-apps = Apps


# Plugins card: how many plugins have updates held back.
store-upd-plugins-held =
    { $n ->
        [one] Das Update von 1 Plugin wird zurückgehalten.
       *[other] Die Updates von { $n } Plugins werden zurückgehalten.
    }

# Plugins card: how many plugins have an update.
store-upd-plugins-have =
    { $n ->
        [one] 1 Plugin hat ein Update
       *[other] { $n } Plugins haben ein Update
    }

# Heading of the Plugins card.
store-upd-card-plugins = Plugins

# Held back card: nothing is held back.
store-upd-nothing-held = Nichts zurückgehalten

# On a row of the Held back card for a thing released while the page is open.
store-upd-released = Nicht zurückgehalten

# Name on the Held back card of a device whose firmware is not named now.
store-upd-device-firmware = Die Firmware eines Geräts

# Tip name of the round button for a device's firmware that is not named now.
store-upd-device-called = die Firmware von Gerät { $id }

# Heading of the Held back card.
store-upd-card-held = Zurückgehalten

# On a row: Trindle's version now, and the one it goes to.
store-upd-version-to = { $from } auf { $to }


# Under Debian's rows: how many of them show.
store-upd-debian-showing = { $shown } von { $total } Debian-Updates angezeigt

# Note on the Trindle and Debian card: which version of Trindle the computer has.
store-upd-has-trindle = Trindle { $version }

# Heading of the card about the daily security updates.
store-upd-card-security = Sicherheitsupdates

# On the security card: its state.
store-upd-security-on = An, jeden Tag
store-upd-card-auto = Automatisch aktualisieren
store-upd-auto-off = Aus

# Firmware card: the computer has no updater.
store-upd-fw-none = Kein Firmware-Update-Programm

# Firmware card: restart to finish.
store-upd-fw-restart = Zum Abschluss neu starten

# On a firmware row with no version installed: the version it goes to.
store-upd-fw-version = Version { $version }

# Note on the firmware card when the updater is missing.
store-upd-fw-install = Installiere fwupd, um die Firmware aktuell zu halten.

# Heading of the Firmware card.
store-upd-card-firmware = Firmware

# Red words when fwupd could not fetch its list.
store-upd-fw-no-list = fwupd konnte die neueste Liste nicht abrufen.

# Red words when Flathub could not be reached.
store-upd-no-flathub = Flathub war nicht erreichbar.
store-upd-no-plugin-catalogue = Der Plugin-Katalog war nicht erreichbar.

# Red words when Debian's lists could not be fetched.
store-upd-no-lists = Trindle konnte die Listen von Debian nicht abrufen.

# Red words when Debian's lists could not be fetched; the reason follows.
store-upd-no-lists-why = Trindle konnte die Listen von Debian nicht abrufen. { $why }

# Red words under a row when its updates could not be held back or released: the list of what is held could not be kept.
store-upd-not-held-list = Trindle konnte es nicht zurückhalten, weil es die Liste der zurückgehaltenen Updates nicht speichern konnte: { $why }.

# The same, for a release.
store-upd-not-released-list = Trindle konnte Updates nicht wieder erlauben, weil es die Liste der zurückgehaltenen Updates nicht speichern konnte: { $why }.

# Red words when Flatpak could not be told a thing is held back.
store-upd-held-not-told = In Apps zurückgehalten, aber Trindle konnte Flatpak nicht entsprechend ändern. Ein anderes Programm, das Apps aktualisiert, könnte es trotzdem installieren.

# Red words when Flatpak could not be told a thing is released.
store-upd-released-not-told = Updates sind in Apps wieder erlaubt, aber Trindle konnte Flatpak nicht entsprechend ändern, daher lässt Flatpak es vielleicht weiterhin aus. Zurückhalten und dann Updates wieder erlauben.

# Red words: the above, then what Flatpak itself said.
store-upd-flatpak-said = { $words } Flatpak meldete: { $why }

# Name of Trindle itself on its row of updates.
store-upd-trindle = Trindle

# Said when a security fix for a boxed app can't be downloaded. { $package } is the package, { $version } the fixed version.
store-patch-not-fetched = Trindle konnte { $package } { $version } nicht herunterladen.

# Said when a security fix for a boxed app was downloaded but isn't there to use.
store-patch-not-found = Trindle konnte das heruntergeladene Paket nicht finden.

# Headline of Updates with looking for updates by itself switched off in Settings and no check pressed yet.
store-upd-off = Die automatische Suche nach Updates ist ausgeschaltet.

# How a card stands with nothing known to wait, looking by itself switched off and no check pressed yet.
store-upd-not-looked = Nicht geprüft

# Tip of the round button that ends an update that is running.
store-upd-stop = Anhalten

# Tip of that button once it has been pressed, while the update ends.
store-upd-stopping = Wird angehalten

# Under a row whose update was stopped.
store-upd-stopped = Angehalten. Drücke auf Aktualisieren, um weiterzumachen.

# Under the Apps card when Install all was stopped.
store-upd-stopped-all = Angehalten. Installiere noch einmal, um weiterzumachen.

# Note under the Apps card.
store-upd-steam-restarts = Steam startet neu, sobald kein Spiel läuft.
