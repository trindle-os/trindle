# machine translated (German), not yet reviewed by a person.

# Name of the Permissions page, in the page list and as its heading.
# SAFETY: needs a human review before it ships
settings-permissions-title = Berechtigungen

# Words people may search for to find the Permissions page, separated by spaces.
settings-permissions-keywords = Berechtigungen Erlauben Datenschutz Flatpak Flathub Sandbox Internet Netzwerk Dateien Ton Mikrofon Kamera Bluetooth Benachrichtigungen Plugins deb X11 XWayland ältere Programme Steam Wine Java Bildschirm Terminal Computer Thunderbolt USB4 Dock Geräte permissions allow privacy

# Red words when a permission could not be changed and nothing more is known.
settings-permissions-not-changed = Berechtigung ließ sich nicht ändern. Erneut versuchen.

# Words beside a plugin when its change was saved but the plugin could not be started again.
# SAFETY: needs a human review before it ships
settings-permissions-plugin-not-restarted = Gespeichert, aber Trindle konnte das Plugin nicht neu starten. Die Änderung gilt ab dem nächsten Start.

# Said beside an app, plugin or switch once a permission change is saved.
settings-permissions-saved = Gespeichert
settings-permissions-version-and-note = { $version }. { $note }
settings-permissions-next-opening = Gespeichert. Gilt ab dem nächsten Öffnen.

# A permission's name and what is true with it off, one after another in a card's help text: { $title } is the permission, { $words } what it means.
settings-permissions-title-and-words = { $title }: { $words }

# Under the Allow older programs switch.
settings-permissions-older-why = Jedes läuft getrennt. Wenn aus, öffnen sie sich nicht.

# Heading of the card with the switch for older programs.
settings-permissions-older = Ältere Programme

# Label and tip of the switch that lets older programs open.
settings-permissions-allow-older = Ältere Programme öffnen

# Help text on the Thunderbolt and USB4 card when the ports only carry screens.
settings-permissions-lets-in-screens = Die Anschlüsse sind nur für Bildschirme, daher kann kein Gerät den Speicher des Computers erreichen. Nichts zu fragen.

# Help text on the Thunderbolt and USB4 card when the ports only carry USB and screens.
settings-permissions-lets-in-usb = Die Anschlüsse sind nur für USB und Bildschirme, daher kann kein Gerät den Speicher des Computers erreichen. Nichts zu fragen.

# Help text on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-lets-in-all = Die Anschlüsse lassen jedes Gerät verbinden, daher gibt es nichts zu fragen. Die Firmware des Computers entscheidet.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry screens.
settings-permissions-short-screens = Nur Bildschirme nutzen die Anschlüsse.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry USB and screens.
settings-permissions-short-usb = Nur USB und Bildschirme nutzen die Anschlüsse.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the firmware lets every device in.
settings-permissions-short-firmware = Die Firmware erlaubt jedem Gerät, sich zu verbinden.

# Under a package's name: its version number is { $v }.
settings-permissions-version = Version { $v }

# Under a plugin's name when it asks for nothing: its version number is { $v }.
settings-permissions-version-asks-nothing = Version { $v }. Es fordert nichts an.

# Under a plugin's name, with no full stop, since more may follow: its version number is { $v }, and { $notes } lists what it may do that matters most, such as "it can act as you and it can type into your windows".
settings-permissions-version-notes = Version { $v }: { $notes }

# Under a plugin's name: the words so far are { $sub }, then the ports it listens on in { $detail }.
settings-permissions-sub-listen = { $sub }. { $detail }

# Red words when a Thunderbolt or USB4 device could not be forgotten.
settings-permissions-not-forgotten = Gerät ließ sich nicht entfernen. Erneut versuchen.

# Heading of the Thunderbolt and USB4 card.
settings-permissions-thunder = Thunderbolt und USB4

# Help text of the Thunderbolt and USB4 card: { $about } is a further sentence, or nothing.
settings-permissions-thunder-about = Erlaubte Thunderbolt- und USB4-Geräte verbinden sich immer ohne Nachfrage. Ein Gerät entfernen, um wieder gefragt zu werden. { $about }

# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-ports = Anschlüsse

# Under The ports while the Thunderbolt and USB4 card is read.
settings-permissions-reading-ports = Anschlüsse werden geprüft…

# Heading of a line on the Thunderbolt and USB4 card.
settings-permissions-devices-allowed = Erlaubte Geräte

# Under a line of the Thunderbolt and USB4 card while it is read.
settings-permissions-reading = Wird geladen…

# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-memory-apart = Speicherschutz

# Heading of the line on the Thunderbolt and USB4 card when the computer has no such ports.
settings-permissions-no-ports = Keine Thunderbolt- oder USB4-Anschlüsse

# Under Devices allowed when the computer has no Thunderbolt or USB4 ports.
settings-permissions-none-plug = Auf diese Weise verbinden sich keine Geräte.

# Heading of the line on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-nothing-ask = Nichts zu fragen

# Under Devices allowed when the ports let every device in themselves.
settings-permissions-every-one = Alle. Die Anschlüsse entscheiden.

# Help text of the Thunderbolt and USB4 card when the computer keeps devices away from memory.
settings-permissions-iommu = Der Computer hindert Geräte außerdem am Zugriff auf anderen Speicher, daher ist das Risiko kleiner. Ein entferntes Gerät bleibt verbunden, bis es abgezogen wird.

# Help text of the Thunderbolt and USB4 card when the computer does not keep devices away from memory.
settings-permissions-no-iommu = Ein entferntes Gerät bleibt verbunden, bis es abgezogen wird. Beim erneuten Einstecken kommt die Frage wieder.

# Heading of the line on the Thunderbolt and USB4 card that lists the devices.
settings-permissions-asked-before = Nachfrage bei neuen Geräten

# Red words when the list of allowed Thunderbolt devices could not be read: the reason is { $why }.
settings-permissions-devices-not-read = Trindle konnte die Liste der erlaubten Geräte nicht lesen: { $why }

# Shown when no Thunderbolt or USB4 device has been allowed always.
settings-permissions-no-device = Noch keine Geräte erlaubt

# Tip of the button that forgets an allowed Thunderbolt or USB4 device.
settings-permissions-forget-device = Gerät entfernen

# Name given to a Thunderbolt or USB4 device that has none.
settings-permissions-a-device = Ein Thunderbolt-Gerät

# Under an allowed device's name when its maker is not known.
# SAFETY: needs a human review before it ships
settings-permissions-may-always = Darf sich immer verbinden

# Under an allowed device's name: the maker is { $vendor }.
# SAFETY: needs a human review before it ships
settings-permissions-made-by = Hergestellt von { $vendor }. Darf sich immer verbinden.

# Headline while the list of apps is being read.
settings-permissions-reading-apps = Es wird geprüft, was Apps nutzen dürfen…

# Headline while Flatpak is still answering: how many apps are listed.
settings-permissions-reading-each =
    { $n ->
        [one] Es wird geprüft, was { $n } App nutzen darf…
       *[other] Es wird geprüft, was { $n } Apps nutzen dürfen…
    }

# Headline when no app or plugin is kept in a box of its own.
settings-permissions-no-apps = Keine Apps oder Plugins in eigener Box

# Headline when exactly one app is kept in a box of its own.
settings-permissions-one-app = Eine App läuft in einer eigenen Box und kann nur nutzen, was Berechtigungen erlaubt.

# Headline: how many apps and plugins are kept in a box of their own.
settings-permissions-many-apps =
    { $n ->
        [one] { $n } App oder Plugin läuft in einer eigenen Box und kann nur nutzen, was Berechtigungen erlaubt.
       *[other] { $n } Apps und Plugins laufen jeweils in einer eigenen Box und können nur nutzen, was Berechtigungen erlaubt.
    }

# Heading of the card for apps from Flathub.
settings-permissions-flathub-apps = Flathub-Apps

# Heading of the card for programs installed in their own folder.
settings-permissions-own-folder = In eigenem Ordner

# Heading of the card for plugins.
settings-permissions-plugins = Plugins

# Heading of the card for AppImages.
settings-permissions-appimages = AppImages

# Heading of the card for programs started from Folders.
settings-permissions-from-folders = Aus Folders gestartet

settings-permissions-other = Weitere Einstellungen

# Under a kind of app on the Permissions page when none is installed.
settings-permissions-none-installed = Keine installiert

# Under a kind of app on the Permissions page when none has been run.
settings-permissions-none-run = Noch keine

# Help text of the Plugins card (the information button).
settings-permissions-plugins-about = Plugins starten mit Einschränkungen, und nur was ein Plugin anfordert, lässt sich erlauben. Ein Hintergrund-Plugin startet nach einer Änderung sofort neu.

# Typing codes card: every short code Trindle swaps for words as words are typed.
settings-permissions-codes = Tippkürzel

settings-permissions-codes-about = Kurze Kürzel, die Trindle beim Tippen durch Wörter ersetzt. Zu jedem wird das Plugin angezeigt, von dem es kommt.

settings-permissions-codes-none = Keine aktiven Kürzel

# Button on a plugin's row: stops that plugin's codes.
# SAFETY: needs a human review before it ships
settings-permissions-codes-off = Kürzel von { $name } ausschalten

settings-permissions-codes-count =
    { $n ->
        [one] Ein Kürzel, { $id }
       *[other] { $n } Kürzel, { $id }
    }

# A code's second line: what it types and who owns it.
settings-permissions-code-types = Tippt „{ $words }“ für { $name }

settings-permissions-codes-more =
    { $n ->
        [one] Ein weiteres Kürzel ist aktiv
       *[other] { $n } weitere Kürzel sind aktiv
    }

# Line on the typing codes card when the plugins folder could not be read: the list may be missing codes.
# SAFETY: needs a human review before it ships
settings-permissions-codes-unread-line = Der Plugin-Ordner konnte nicht gelesen werden

# Red words under that line.
# SAFETY: needs a human review before it ships
settings-permissions-codes-unread = Trindle konnte den Plugin-Ordner nicht lesen, daher fehlen möglicherweise einige Kürzel.

settings-permissions-kind-tip = Art der App

# Heading of the card for programs that are not in a box.
settings-outside-heading = Außerhalb einer Box

# Help text of that card (the information button): what Trindle can and cannot do for them.
settings-outside-about = Trindle prüft alle paar Sekunden und meldet, was es findet. Es kann solche Programme nicht aufhalten und kann eines übersehen, das nur kurz läuft. Programme in einer Box können nur nutzen, was die Box erlaubt.

# Label of the switch for the notice about the network.
settings-outside-network = Bei Netzwerknutzung melden

# Label of the switch for the notice about the person's files.
settings-outside-files = Bei Dateizugriff melden

# Tip of the round button that makes a program be said again; { $name } is the program.
settings-outside-forget = { $name } entfernen

# Under a program marked fine for the network.
settings-outside-fine-network = Netzwerknutzung wird nicht gemeldet.

# Under a program marked fine for the person's files.
settings-outside-fine-files = Geöffnete Dateien werden nicht gemeldet.

# The line in the card when no program is marked fine.
settings-outside-no-fine = Keine Programme ignoriert

# Heading of the card for downloaded files.
settings-downloads-heading = Heruntergeladene Dateien

# Help text of that card (the information button).
settings-downloads-about = Dateien in Downloads und Dateien, die der Browser als heruntergeladen markiert hat, öffnen sich in einer Box. Das Programm, das eine öffnet, bekommt nur diese Datei, schreibgeschützt, ohne Internet oder Ordner. Die Öffnen-Taste eines Browsers ist ausgenommen, da sie das Programm selbst startet.

# Label of the switch that opens downloaded files in a box.
settings-downloads-box = In einer Box öffnen

# Tip of the switch that opens one type of downloaded file as normal; { $kind } is the type, such as pdf.
settings-downloads-normal = { $kind }-Dateien normal öffnen

# Name of a file type in the list; { $kind } is the ending, such as pdf.
settings-downloads-type = { $kind }-Dateien

# The line in the card when no downloaded file has been opened in a box yet.
settings-downloads-none = Noch keine Dateitypen

# Behind the i beside a box's folders switch (AppImages and programs started from Folders); "this" and "it" are that switch.
settings-permissions-files-off-about = Wenn das aus ist, bekommt die App nur die Datei, die mit ihr geöffnet wurde. Zum Speichern an anderen Orten muss es an sein.
