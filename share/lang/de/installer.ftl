
# machine translated (German), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = { $name } installieren

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Willkommen

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Datenträger

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Datenschutz

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Passwort

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Konto

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Bereit

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Installation

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Fertig

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Vorbereitung

# Red line at the foot when the installer's helper could not be started.
installer-no-start = Der Installer ließ sich nicht starten: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = Der Plan ließ sich nicht lesen.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = Der Plan ließ sich nicht lesen: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = Die Installation wurde angehalten. Es wurde nichts weiter geschrieben.

# Name of the round button at the foot that goes back a page.
installer-back = Zurück

# Name of the main button at the foot that goes to the next page.
installer-next = Weiter

# Name of the main button at the foot of the Ready page that starts the install.
# SAFETY: needs a human review before it ships
installer-install = Installieren

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = Jetzt neu starten

# Beside the keyboard test box on the first page.
installer-try-keyboard = Tastatur ausprobieren

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Zum Testen der Tastatur tippen

# Note beside Install after one press, when the second press writes beside another system.
# SAFETY: needs a human review before it ships
installer-arm = Zum Installieren noch einmal klicken

# Note beside Install after one press, when the second press erases a whole disk.
# SAFETY: needs a human review before it ships
installer-arm-erase = Zum Löschen und Installieren noch einmal klicken

# Note beside Next on the first page while no language is chosen.
installer-missing-language = Wähle eine Sprache
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Wähle die Sprache von Trindle

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Wähle eine Tastatur

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Zeitzone festlegen

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Datenträger wählen

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Die Laufwerke werden neu gelesen

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Datenträger-Passwort zweimal gleich eingeben

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Gib einen Anmeldenamen ein

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Computernamen eingeben

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Passwort zweimal eingeben

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Ring oder Leiste wählen

installer-flatpak-no-browser = Es wird kein Webbrowser installiert

# Title of the first page.
installer-welcome-title = Willkommen bei { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Sprache
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Sprache von Trindle

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Tastatur

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Zeit

# Under a card's head while nothing has been chosen in its list.
installer-select = Auswählen

# Title of the disk page.
installer-disks-title = Datenträger für { $name }

# Sentence under the title of the disk page.
installer-disks-help = Ersetzt alles auf dem gewählten Datenträger, außer die Installation neben dem Vorhandenen ist gewählt.

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle hat keinen ausreichend großen Datenträger gefunden. Es braucht 20 GB.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = Ganzen Datenträger löschen

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Datenträger mit { $what } teilen

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } bleiben für das, was jetzt dort ist, und { $mine } sind für Trindle

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = Freier Platz

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } und { $last }

# Under a disk's name: what is on it.
installer-disk-has = Enthält { $list }

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = Enthält { $list }, verschlüsselt

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = Enthält ein verschlüsseltes System

# Under a disk's name: there is nothing on it.
installer-disk-empty = Leer

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = Enthält Dateien, aber kein System, das Trindle erkennt

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = Auslagerungsdatei, { $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = Auslagerungsdatei anlegen

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Flatpak installieren

# The two answers to that card's question.
installer-flatpak-yes = Ja
installer-flatpak-no = Nein

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Secure Boot ist eingeschaltet, daher ist kein Ruhezustand möglich, aber eine Auslagerungsdatei hilft trotzdem, wenn der Speicher knapp wird. Sie wird nur angelegt, wenn auf dem Datenträger reichlich Platz ist.

# Title of the page about encrypting the disk.
installer-privacy-title = Datenträgerverschlüsselung

# Head of the card with the three choices.
installer-privacy-locked = Datenträgersperre

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = Nicht verschlüsseln

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Verschlüsseln, Passwort beim Start abfragen

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Verschlüsseln, mit TPM-Chip entsperren

# Head of the card about the TPM chip.
installer-privacy-about = TPM-Chip

# In the card about the chip, on a computer that has one.
installer-privacy-chip = Der Computer hat einen TPM-Chip. Beim ersten Start nach der Installation wird einmal nach dem Passwort gefragt, während der Chip eingerichtet wird. Danach entsperrt der Chip den Datenträger. Das Passwort aufbewahren. Es wird gebraucht, wenn der Chip ersetzt oder der Datenträger in einen anderen Computer eingebaut wird.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = Der Computer hat keinen TPM-Chip, den Trindle nutzen kann, daher wird bei jedem Start nach dem Passwort gefragt.

# Title of the disk password page.
installer-disk-title = Datenträger-Passwort

# Head of the card with the disk password boxes, and the name of the first box.
# SAFETY: needs a human review before it ships
installer-disk-password = Passwort für den Datenträger

# Name of the round button that makes up a passphrase.
installer-disk-suggest = Passphrase vorschlagen

# Label and name of the second box of a password, where it is typed again.
installer-same-again = Passwort wiederholen

# Red line under the password boxes when the two do not match.
# SAFETY: needs a human review before it ships
installer-mismatch = Die beiden Passwörter stimmen nicht überein.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = Kopie auf Papier

# Words in that card.
installer-disk-write-down-text = Das Passwort auf Papier notieren und sicher aufbewahren, getrennt vom Computer. Ohne das Passwort kann niemand den Datenträger je öffnen. Es gibt keinen anderen Weg hinein. Eine Passphrase aus vier gewöhnlichen Wörtern lässt sich leicht tippen und schwer erraten.

# Title of the account page.
installer-you-title = Benutzerkonto

# Head of the card with the name boxes.
installer-account = Namen

# Label and name of the box for the person's name.
installer-your-name = Vollständiger Name

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = Max Mustermann
installer-user-name-example = max
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = Anmeldename

# Label and name of the box for the computer's name.
installer-host-name = Computername

# Head of the card with the password boxes.
installer-your-password = Passwort

# Label and name of the first password box.
# SAFETY: needs a human review before it ships
installer-password = Passwort

# Label of the strength meter and the name a screen reader gives it.
installer-strength = Passwortstärke

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Gib einen Anmeldenamen ein.

# Red line under the account boxes: a name is too long.
installer-name-too-long = Dieser Name ist zu lang.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = Beginne mit einem Buchstaben a-z.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Nur a-z, 0-9, - und _.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = Dieser Name wird schon vom System verwendet.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Computer benennen.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Nur Buchstaben, Ziffern und - verwenden.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Sofort erraten.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] In etwa { $n } Minute erraten.
       *[other] In etwa { $n } Minuten erraten.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] In etwa { $n } Stunde erraten.
       *[other] In etwa { $n } Stunden erraten.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] In etwa { $n } Tag erraten.
       *[other] In etwa { $n } Tagen erraten.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] Erraten würde etwa { $n } Jahr dauern.
       *[other] Erraten würde etwa { $n } Jahre dauern.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = Erraten würde länger dauern als die gesamte überlieferte Geschichte.

# Title of the Ready page.
installer-ready-title = Bereit zur Installation

# Head of the card about security updates.
installer-ready-security = Sicherheitsupdates

# In the card about security updates.
installer-ready-security-text = { $name } installiert jeden Tag die Sicherheitskorrekturen von Debian. Ausschalten unter Einstellungen, Über den Computer.
installer-ready-notice = Freie Open-Source-Software unter der GNU GPL Version 3, ohne Gewährleistung.

# Sentence under the title when a whole disk will be replaced.
# SAFETY: needs a human review before it ships
installer-ready-replaced = Alles auf { $disk } wird ersetzt.

# Sentence under the title when the install goes beside what is there.
installer-ready-kept = Alles auf { $part } bleibt erhalten, aber sichere es vorher. Ein Stromausfall beim Verkleinern kann Dateien kosten.

# Sentence under the title when no disk has been chosen.
installer-ready-none = Kein Datenträger gewählt

# Name of a row in the list: the whole disk will be used.
installer-ready-whole = Ganz { $disk }

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-whole-text = Alles darauf wird durch { $name } ersetzt.

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = Neben { $part }

# Words of that row.
installer-ready-beside-text = { $part } wird auf { $size } verkleinert, und { $name } wird im frei gewordenen Platz installiert.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = Kein Datenträger

# Words of that row.
installer-ready-no-disk-text = Wähle einen Datenträger.

# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = Nicht verschlüsselt

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-plain-text = Jeder, der den Datenträger ausbaut, kann ihn lesen.

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = Verschlüsselt

# Words of that row when a password is typed at each start.
installer-ready-locked-password = Das Passwort wird bei jedem Start eingegeben.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = Das Passwort wird einmal eingegeben, danach entsperrt der TPM-Chip den Datenträger.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Dazu eine Auslagerungsdatei mit { $gb } GB.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Braucht einen TPM-Chip, den Trindle nutzen kann.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = Der Computer hat einen TPM-Chip, der einen verschlüsselten Datenträger entsperren kann.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = Der Computer hat keinen TPM-Chip, den Trindle nutzen kann.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle auf { $trindle }, Tastatur { $keyboard }, Zeit { $zone }.

# Title of the page shown while the install runs.
installer-installing-title = { $name } wird installiert

# Head of the card that holds the short tour.
installer-tour = Ein kurzer Rundgang

# Title of the last page.
installer-done-title = { $name } installiert

# Head of the card that repeats the warning about the disk password.
installer-done-keep = Datenträger-Passwort

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = Der Datenträger ist verschlüsselt. Beim ersten Start wird einmal nach dem Datenträger-Passwort gefragt, während der Chip eingerichtet wird, danach öffnet sich der Datenträger von selbst. Das Passwort auf Papier notieren und sicher aufbewahren, getrennt vom Computer. Ohne das Passwort kann niemand den Datenträger je öffnen.

# In that card when the password is typed at each start.
installer-keep-password = Der Datenträger ist verschlüsselt. Falls noch nicht geschehen, das Datenträger-Passwort auf Papier notieren und sicher aufbewahren, getrennt vom Computer. Ohne das Passwort kann niemand den Datenträger je öffnen.

# Title of the first slide.
installer-slide-ring = Alles in einem Kreis
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Alles in einem Menü

# Words of the first slide.
installer-slide-ring-text = Den Zeiger an den Bildschirmrand bewegen und klicken, um den Ring zu öffnen. Außen liegen die Programme, in der Mitte die Uhrzeit und die Schalter.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Den Knopf am linken Ende der Leiste oder die Super-Taste drücken, um das Menü zu öffnen. Im Menü liegen die Programme, daneben die Regler für Ton und Helligkeit und die Schalter.

# Title of the second slide.
installer-slide-snapshots = Ein schlechtes Update rückgängig machen

# Words of the second slide.
installer-slide-snapshots-text = Trindle macht vor und nach jeder Softwareänderung einen Schnappschuss des Systems. Das System lässt sich in den Einstellungen auf jeden davon zurücksetzen, oder über das Startmenü, wenn der Computer nicht startet.

# Title of the third slide.
installer-slide-apps = Apps, die nicht im Weg sind

# Words of the third slide.
installer-slide-apps-text = Flathub-Apps, die eigenen Apps von Debian, AppImages und Softwarequellen an einem Ort, mit Sicherungen, die sich auf einen anderen Computer mitnehmen lassen.

# Title of the fourth slide.
installer-slide-yours = Persönlich gestalten

# Words of the fourth slide.
installer-slide-yours-text = Hell oder Dunkel wählen, Töne aussuchen und eine Zwischenablage nutzen, die sich Kopiertes merkt.

# Title of the fifth slide.
installer-slide-small = Klein und leise

# Words of the fifth slide.
installer-slide-small-text = Die Oberfläche braucht wenig Speicher und startet in wenigen Sekunden, sodass sich ein älteres Notebook wieder wie neu anfühlt.

# Title of the tour slide about the ring.
installer-tour-ring = Der Ring ist die ganze Oberfläche

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Am Bildschirmrand klicken, dann öffnet sich der Ring

# Note on the ring picture, at the time.
installer-tour-ring-time = Uhrzeit und Datum sind in der Mitte

# Note on the ring picture, at the programs.
installer-tour-ring-programs = Programme liegen außen herum

# Note on the ring picture, at the switches.
installer-tour-ring-switches = Schalter für Ton, Bildschirm, alle Apps, Wachhalten und Ausschalten

# Title of the tour slide about Settings.
installer-tour-settings = Einstellungen in einfachen Worten

# Note on the Settings picture, at Network.
installer-tour-settings-network = Unter Netzwerk mit einem Wi-Fi-Netzwerk verbinden

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Hell oder dunkel, jederzeit

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Zwanzig Farben, oder eine andere eintippen

# Title of the tour slide about Apps.
installer-tour-apps = Apps für alles andere

# Note on the Apps picture, at the list.
installer-tour-apps-many = Tausende kostenlose Programme, von Flathub und Debian

# Note on the Apps picture, at updates.
installer-tour-apps-updates = Updates für alles, auch für Trindle selbst

# Title of the tour slide about voice control.
installer-tour-voice = Mit dem Computer sprechen

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = Die Sprachsteuerung findest du in den Einstellungen unter Ring
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = Die Sprachsteuerung findest du in den Einstellungen unter Leiste

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Drücke einmal auf Sprachsteuerung hinzufügen. Der Download ist etwa 150 MB groß und dauert ein paar Minuten

# Note on the voice picture, about what to say.
installer-tour-voice-say = Tippe dann auf die Mitte des Rings und sage den Namen einer App, „lauter“ oder „Wi-Fi-Einstellungen“
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Halte dann den Menüknopf gedrückt und sage den Namen einer App, „lauter“ oder „Wi-Fi-Einstellungen“

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = Sprache wird auf dem Computer verstanden und nie woandershin gesendet

# Title of the tour slide about snapshots.
installer-tour-snapshots = Zum Stand vor einer Änderung zurückkehren

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle macht vor jedem Update einen Schnappschuss

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = Wenn etwas kaputtgeht, über das Startmenü zurückkehren

# Name of the picture of the ring, and the head of its card.
installer-live-caption = Der Ring, mit allem darin
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = Die Leiste, mit ihrem Menü

# Head of the card with the three first things to do.
installer-live-begin = Erste Schritte

# Name of the first thing to do.
installer-live-open = Den Ring öffnen
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Das Menü öffnen

# Name of the second thing to do.
installer-live-speak = Sprachsteuerung nutzen

# Name of the third thing to do.
installer-live-tab = Alles im Ring
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = Alles im Menü

# The choice of the dark look.
installer-live-dark = Dunkel

# The choice of the light look.
installer-live-light = Hell

# Name the screen reader gives to the choice between dark and light.
installer-live-look = Hell oder dunkel

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = Erst umsehen

# Name of the main button that opens the installer.
installer-live-install = { $name } installieren

# Foot of the install page while room is made on the disk.
installer-step-room = Festplatte wird partitioniert

# Foot of the install page while the disk is prepared.
installer-step-prepare = Datenträger vorbereiten

# Foot of the install page while a place is made beside another system.
installer-step-place = Partitionen für Trindle werden erstellt

# Foot of the install page while the disk is looked at.
installer-step-check = Prüfen, was schon auf dem Datenträger ist

# Foot of the install page while another system is made smaller.
installer-step-smaller = Das andere System verkleinern

# Foot of the install page while the disk is encrypted.
installer-step-lock = Verschlüsselung läuft

# Foot of the install page while the TPM chip is set up.
installer-step-chip = TPM-Chip einrichten

# Foot of the install page while the system is copied.
installer-step-copy = Trindle auf den Datenträger kopieren

# Foot of the install page while settings are written.
installer-step-settings = Einstellungen schreiben

# Foot of the install page while the person's account is made.
installer-step-account = Konto wird angelegt

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Dateien, die nur der USB-Stick braucht, werden entfernt

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Flatpak wird hinzugefügt

# Foot of the install page while the start-up files are made.
installer-step-startup = Startdateien erstellen

# Foot of the install page while the boot menu is set up.
installer-step-boot = Startmenü einrichten

# Foot of the install page while snapshots are set up.
installer-step-snapshots = Schnappschüsse einrichten

# Foot of the install page at the very end.
installer-step-finishing = Abschließen

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } konnte nicht starten: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } wurde nicht beendet. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = { $path } ließ sich nicht schreiben: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } ist kein Datenträger.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } ist kein Datenträger.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = Es wurde kein Datenträger gewählt.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Diesen Anmeldenamen kann Trindle nicht verwenden.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Diesen Computernamen kann Trindle nicht verwenden.

# Red line at the foot: the language cannot be used.
installer-bad-language = Diese Sprache kann Trindle nicht verwenden.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Diese Tastatur kann Trindle nicht verwenden.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Diese Zeitzone kann Trindle nicht verwenden.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = Dieser Name enthält ein Zeichen, das Trindle nicht verwenden kann.

# Red line at the foot: a password has a line break in it.
# SAFETY: needs a human review before it ships
installer-bad-password = Ein Passwort darf keinen Zeilenumbruch enthalten.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = Der zweite Teil des Installationsprogramms muss als root laufen.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = Der Datenträger hat keine Boot-Partition zum Mitnutzen, daher kann Trindle nicht neben dem Vorhandenen installiert werden.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle hat die neue Partition nicht gefunden.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = Die Größe von { $part } ließ sich nicht lesen.

# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle kann { $fs }-Partitionen nicht verkleinern.

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle kann eine Partition unbekannten Typs nicht verkleinern.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = Zum Verschlüsseln des Datenträgers wird ein Passwort gebraucht.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = Ein Passwort aus 4 bis 12 Ziffern würde als PIN gelesen.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = Das System ließ sich nicht kopieren: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = Das System ließ sich nicht kopieren. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = Es ist nicht genug Platz für eine Auslagerungsdatei.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = Der Platz ist zu klein für eine Auslagerungsdatei.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindle konnte nicht lesen, wo die Auslagerungsdatei auf dem Datenträger liegt.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindle konnte die neuen Partitionen nicht erkennen.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = Die Zeitzone ließ sich nicht einstellen: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle konnte das Startmenü nicht installieren.

# Name of that button after one press, when a second press goes ahead.
installer-sure = Installation bestätigen

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = Sieh, was geöffnet ist, nutze die Zwischenablage und zeige den Desktop mit einer Taste

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } ist der Stick, von dem Trindle gerade läuft.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } wird gerade benutzt. Schließe alles, was es benutzt, und wähle es dann noch einmal.

# Said beside how far the install has got, once it has started.
installer-started = Installation läuft

# The button that ends an install under way.
installer-halt = Anhalten

# Beside Stop after its first press.
installer-halt-sure = Installation anhalten? Der alte Inhalt des Datenträgers ist bereits weg.

# While an install is being stopped.
installer-halting = Wird angehalten

# When Stop could not let go of the disk.
installer-halt-stuck = Trindle konnte den Datenträger nicht freigeben. Starte den Computer neu und versuche es erneut.

# The copy is done and the person is still answering.
installer-step-waiting = Kopiert. Warten auf Antworten.

installer-already-running = Ein anderes Installationsprogramm läuft bereits.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle braucht mindestens 1 GB Speicher, und der Computer hat weniger.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = Datenträgerverschlüsselung braucht einen UEFI-Start, den der Computer nicht nutzt.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = Windows auf { $part } wurde in den Ruhezustand versetzt oder mit Schnellstart heruntergefahren. Wenn du es jetzt verkleinerst, könnten Dateien verloren gehen. Starte Windows, wähle Neu starten und versuche es dann erneut.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle ist installiert, konnte aber die Schnappschüsse nicht einrichten: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle ist installiert, konnte die Schnappschüsse aber nicht zum Startmenü hinzufügen: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = Nicht alles wurde eingerichtet

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle konnte keine Passphrase erzeugen. Stattdessen eine eintippen.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } ist nicht der Datenträger, der angezeigt wurde. Wähle den Datenträger noch einmal.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = Die Firmware ist 32-Bit, deshalb braucht Trindle die ganze Festplatte.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } hat keine GPT-Partitionstabelle, daher kann Trindle nicht neben dem Vorhandenen darauf installiert werden.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = Die Boot-Partition auf dem Datenträger ist zu klein zum Mitnutzen, daher kann Trindle nicht neben dem Vorhandenen installiert werden.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle ist installiert, konnte aber die Auslagerungsdatei nicht anlegen: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindle konnte { $dev } nach dem Einrichten nicht erkennen.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = Alles auf { $disk } wird ersetzt ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } wurde beendet, bevor es fertig war: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = Der TPM-Chip konnte nicht eingerichtet werden, daher fragt der Datenträger bei jedem Start des Computers nach dem Passwort.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle ist installiert, aber der Bildschirm für das Datenträger-Passwort nutzt vielleicht eine amerikanische Tastatur.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle ist installiert, konnte aber den Anmeldebildschirm nicht einschalten: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle ist installiert, aber Flatpak konnte nicht hinzugefügt werden: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak wurde hinzugefügt, aber seine Teile bleiben beim Ausschalten erhalten: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle ist installiert, erhält aber noch keine eigenen Updates: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle ist installiert, aber die täglichen Schnappschüsse des persönlichen Ordners sind aus. Einschalten unter Einstellungen, Schnappschüsse.

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle ist installiert, konnte sich aber nicht in die Startliste des Computers eintragen: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = Das Konto { $user } des USB-Sticks konnte nicht aus dem neuen System entfernt werden.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Kleiner als der Speicher des Computers, daher kein Ruhezustand möglich.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB, genug für den Ruhezustand

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = Größe der Auslagerungsdatei

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle wird installiert

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle hat keinen Datenträger gefunden, den es nutzen kann. Es braucht 20 GB. Manche Laptops verbergen den Datenträger: Stelle den Speichermodus im BIOS auf AHCI. Wenn Windows darauf ist, richte zuerst Windows für AHCI ein, sonst startet es nicht.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = die Pakete für Flatpak auf dem Stick können nicht gelesen werden

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle ist installiert, aber die Flatpak-Kopie vom Stick liegt noch auf der Festplatte: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Verschlüsseln, mit TPM-Chip und PIN entsperren

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = Der Computer hat einen TPM-Chip. Beim ersten Start nach der Installation wird einmal nach dem Passwort gefragt, während der Chip eingerichtet wird. Danach entsperrt der Chip den Datenträger, wenn die PIN eingegeben wird, und sperrt sich nach einigen falschen PINs selbst. Das Passwort aufbewahren. Es wird gebraucht, wenn die PIN vergessen, der Chip ersetzt oder der Datenträger in einen anderen Computer eingebaut wird.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = PIN wiederholen

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = Die PIN muss 6 bis 12 Ziffern haben.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = Die beiden PINs stimmen nicht überein.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Dieselbe PIN zweimal eingeben

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = Für den Chip wird eine PIN mit 6 bis 12 Ziffern gebraucht.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = Das Passwort wird einmal eingegeben, danach entsperrt der TPM-Chip den Datenträger mit der PIN.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = Der Datenträger ist verschlüsselt. Beim ersten Start wird einmal nach dem Datenträger-Passwort gefragt, während der Chip eingerichtet wird, danach entsperrt der Chip den Datenträger mit der PIN. Das Passwort auf Papier notieren und sicher aufbewahren, getrennt vom Computer. Ohne das Passwort kann niemand den Datenträger je öffnen.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Mit Flatpak.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Ohne Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle beta
# Line under the beta heading.
installer-beta-line = Rückmeldungen sind herzlich willkommen.
# Button in the beta note that opens the report window.
installer-beta-send = Problem melden oder Feedback geben
installer-privacy-chip-bios = Benötigt UEFI-Start.
installer-privacy-chip-32 = Benötigt 64-Bit-UEFI-Start.
installer-chip-needs-64 = Der TPM-Chip benötigt einen 64-Bit-UEFI-Start, den der Computer nicht hat.
