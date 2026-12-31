
# machine translated (German), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = Berechtigungen für { $app }

# Under the list of switches in the permission window when all start off.
store-ask-above-off = Noch nichts erlaubt

# Tip of the button that turns every switch on.
# SAFETY: needs a human review before it ships
store-ask-allow-all = Alles erlauben

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = Auswahl behalten
store-first-title = { $app } ist erlaubt
store-first-asks = Fragt vorher
store-first-may-record = Kann genutzt werden
store-first-next = Ab dem nächsten Öffnen
store-first-close = Schließen
store-mic-asks = { $app } die Nutzung des Mikrofons erlauben?
store-mic-late = { $app } wartet nicht mehr. Nach dem Erlauben in { $app } erneut versuchen.
store-mic-never = Nie erlauben
store-mic-allow = Erlauben
store-mic-always = Immer erlauben
store-sandbox-did-not-open = { $app } hat sich in seiner Sandbox nicht geöffnet
store-sandbox-off-can = Bei ausgeschalteter Sandbox kann { $app } alles in diesem Konto lesen, ändern und löschen und ändern, was anderen Apps erlaubt ist.
store-sandbox-on-may-not = Bei eingeschalteter Sandbox öffnet sich { $app } möglicherweise nicht.
store-sandbox-turn-off = Sandbox ausschalten?
store-sandbox-flathub-can = Mit allem, was Flatpak erlauben kann, kann { $app } alles in diesem Konto lesen, ändern und löschen und ändern, was anderen Apps erlaubt ist. Das ist nicht dasselbe wie keine Sandbox und reicht möglicherweise nicht aus.
store-sandbox-flathub-may-not = Ohne das öffnet sich { $app } möglicherweise nicht.
store-sandbox-flathub-allow = Alles erlauben, was Flatpak erlauben kann?
store-sandbox-from-flathub = { $app }, von Flathub
store-sandbox-no = Nein
store-sandbox-yes = Ja
store-sandbox-not-saved = Nicht gespeichert
store-sandbox-from-debian = { $package } { $version }, von Debian
store-sandbox-from-github = { $package } { $version }, von github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }, aus einer Datei
store-sandbox-from-image = { $file }, aus einer Datei
store-sandbox-where = Seine Sandbox lässt sich unter Einstellungen, Berechtigungen ausschalten.
store-sandbox-flathub-where = Unter Einstellungen, Berechtigungen lässt sich mehr erlauben.
store-boxed-not-there = { $app } ist nicht auf diesem Computer
store-boxed-not-there-package = Die App wurde deinstalliert, ihr Starter blieb zurück.
store-boxed-not-there-file = Die Datei fehlt: { $file }
store-boxed-did-not-open = { $app } hat sich nicht geöffnet
store-boxed-part-missing = Etwas Benötigtes fehlt.
store-boxed-older-off = { $app } braucht möglicherweise seine älteren Fenster
store-boxed-older-off-where = Sie sind dafür unter Einstellungen, Berechtigungen ausgeschaltet.
store-boxed-files-refused = { $n ->
        [one] { $app } hat { $n } Datei nicht erhalten
       *[other] { $app } hat { $n } Dateien nicht erhalten
    }
store-boxed-files-refused-why = Verknüpfungen und Systemdateien werden nie weitergegeben.
store-boxed-no-bus = { $app } wurde ohne einige Teile geöffnet
store-boxed-no-bus-why = Dateiauswahl, Symbol im Infobereich und Benachrichtigungen funktionieren nicht.
store-boxed-launchers-left = Nicht zu den Apps hinzugefügt, weil ein anderes Programm denselben Namen hat oder die Ausführung in einer Box nicht möglich ist: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } konnte einen Link nicht öffnen
store-link-no-browser = Es ist kein Browser ausgewählt. Er lässt sich unter Einstellungen, Standard-Apps auswählen.
store-link-no-mail = Es ist keine E-Mail-App ausgewählt. Sie lässt sich unter Einstellungen, Standard-Apps auswählen.
store-link-no-app = Keine App öffnet { $kind }-Links.
store-link-not-started = { $opener } ist nicht gestartet.
store-link-kind = Links von dieser Art öffnen sich nicht aus einer Sandbox.
store-link-many = Zu viele Links auf einmal.
store-link-asks = { $app } möchte { $opener } öffnen
store-link-open = Öffnen
