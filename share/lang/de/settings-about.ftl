
# machine translated (German), not yet reviewed by a person.

# Name of the About page in the Settings side bar and its title.
settings-about-title = Über den Computer

# Words the Settings search matches the About page by, in lower case.
settings-about-keywords = hostname computername netzwerkname über system version debian trindle speicher arbeitsspeicher ram prozessor cpu datenträger grafik bildschirm modell kernel rolling release aktivität laufende programme ausgelastet task-manager systemmonitor laufwerke usb platz

# What is shown when a fact about the computer cannot be found.
settings-about-unknown = Unbekannt

# The processor line; model is its name and cores how many threads it runs at once.
settings-about-processor =
    { $cores ->
        [one] { $model }, { $cores } Thread
       *[other] { $model }, { $cores } Threads
    }

# The graphics line for an Intel graphics chip.
settings-about-gpu-intel = Intel-Grafik

# The graphics line for an AMD graphics chip.
settings-about-gpu-amd = AMD-Grafik

# The graphics line for an NVIDIA graphics chip.
settings-about-gpu-nvidia = NVIDIA-Grafik

# The graphics line inside a virtual machine.
settings-about-gpu-virtual = Grafik der virtuellen Maschine

# The graphics line for a graphics chip of a kind Trindle does not name.
settings-about-gpu-other = Andere Grafik

# One screen in use: its size in pixels and how many times a second it redraws.
settings-about-screen = { $width } × { $height } bei { $hz } Hz

# Figure on the memory tile: how much memory is in use now; amount is like 5.0 GB.
settings-about-in-use = { $amount } belegt

# Figure on the disk tile: how much disk is free; amount is like 290 GB.
settings-about-free = { $amount } frei

# Words under the figure on the memory and disk tiles: the whole size; amount is like 16 GB.
settings-about-of = von { $amount }

# The sentence at the top of About; version is Trindle's version and on is how long the computer has been on, like "3 hours".
settings-about-said = Trindle { $version }. Seit { $on } eingeschaltet.

# The same sentence at the top of About when the disk is nearly full.
settings-about-said-full = Trindle { $version }. Seit { $on } eingeschaltet. Der Datenträger ist fast voll.

# How long a start took, under a minute, in the list of starts; n is like 9.8.
settings-about-boot-seconds = { $n } Sekunden

# How long a start took, a minute or more, in the list of starts; n is like 1:05.2.
settings-about-boot-minutes = { $n } Minuten

# How long the computer has been switched on, under an hour.
settings-about-up-minutes =
    { $n ->
        [one] { $n } Minute
       *[other] { $n } Minuten
    }

# How long the computer has been switched on, under two days.
settings-about-up-hours =
    { $n ->
        [one] { $n } Stunde
       *[other] { $n } Stunden
    }

# How long the computer has been switched on, two days or more.
settings-about-up-days =
    { $n ->
        [one] { $n } Tag
       *[other] { $n } Tage
    }

# Red words under the computer name box when the name is not allowed.
settings-about-name-bad = Verwende nur Buchstaben, Zahlen und Bindestriche. Beginne und ende nicht mit einem Bindestrich.

# Words under the computer name box while the password window is open.
settings-about-name-waiting = Warten auf das Passwort…

# Red words under the computer name box when renaming failed.
settings-about-name-failed = Der Computer konnte nicht umbenannt werden.

# Words under the computer name box after renaming worked.
settings-about-name-done = Geöffnete Programme verwenden den neuen Namen nach der nächsten Anmeldung.

# Placeholder and spoken name of the typing box for the computer's name.
settings-about-name-entry = Computername

# Tip of the save button beside the computer name box.
settings-about-rename = Computer umbenennen

# Bold line of the computer name setting.
settings-about-name = Computername

# Heading of the card with the computer's name.
settings-about-name-group = Name

# Heading of the card about the computer's hardware.
settings-about-hardware = Computer

# Heading of the card about the software.
settings-about-software = Software

# Bold line naming Trindle's compositor.
settings-about-sw-compositor = Trindles eigener Compositor

# Bold line saying how many apps are installed; n is the count.
settings-about-sw-apps =
    { $n ->
        [one] { $n } App
       *[other] { $n } Apps
    }

# Heading of the card with the ways to Activity and Drives.
settings-about-more = Mehr Details

# Bold line of the setting that opens Activity.
settings-about-activity = Laufende Programme

# Tip of the arrow that opens the Activity program.
settings-about-activity-name = Aktivität

# Bold line of the setting that opens Drives.
settings-about-drives = Laufwerke und Platz

# Tip of the arrow that opens the Drives program.
settings-about-drives-name = Laufwerke

# Red words under the start-up times line when the file could not be saved.
settings-about-times-failed = Trindle konnte die Startzeiten nicht in Downloads speichern.

# First line of the saved start-up times file: the two columns, separated by a comma.
settings-about-times-heading = Datum und Uhrzeit,Sekunden

# File name of the saved start-up times, in Downloads.
settings-about-times-file = Trindle Startzeiten.csv

# Words under the start-up times line after the file was saved; file is the file's name.
settings-about-times-saved = In Downloads, als { $file }

# Label of the word button that saves every start-up time.
settings-about-times-save = Speichern

# Spoken name of the Save button for the start-up times.
settings-about-times-save-spoken = Alle Startzeiten in Downloads speichern

# Bold line of the setting that saves the start-up times.
settings-about-times-keep = Jede Startzeit speichern

# Heading of the card with the last ten start-up times.
settings-about-times = Die letzten zehn Starts

# Heading of the memory tile.
settings-about-memory = Speicher

# Heading of the disk tile.
settings-about-disk = Datenträger

# Heading of the card on About that holds the switch and the optional names for problem reports.
settings-about-reports = Problemberichte

# Switch: whether Trindle asks about problems and about sharing reports. Name of the switch for the screen reader too.
settings-about-reports-offer = Senden von Berichten anbieten

# Box for the optional Buildmorphic username, also its name for the screen reader. Buildmorphic is a name.
settings-about-reports-name = Buildmorphic-Benutzername

# Box for the optional GitHub name, also its name for the screen reader. GitHub is a name.
settings-about-reports-github = GitHub-Name

# Name of the round button that opens the Buildmorphic community website, and of its line.
settings-about-reports-community = Community

# Said under the switch when it is turned off and reports that were waiting to be sent were deleted; n is how many.
settings-about-reports-deleted =
    { $n ->
        [one] Aus. { $n } wartender Bericht wurde gelöscht.
       *[other] Aus. { $n } wartende Berichte wurden gelöscht.
    }

# Said in red under the switch when it is turned off but some waiting reports could not be deleted; n is how many.
settings-about-reports-kept =
    { $n ->
        [one] Aus, aber { $n } wartender Bericht konnte nicht gelöscht werden.
       *[other] Aus, aber { $n } wartende Berichte konnten nicht gelöscht werden.
    }

# Heading of the card with the switch for looking for updates.
settings-about-updates = Updates

# Bold line of the switch for looking for updates by itself; also the switch's name for a screen reader.
settings-about-updates-by-itself = Nach Updates suchen

# Words under the Check for updates switch while the password window is open.
settings-about-updates-waiting = Warten auf das Passwort…

# Bold line of the switch for Debian's security fixes; also the switch's name for a screen reader.
settings-about-security = Sicherheitsupdates

# Warning line under the Security updates switch when it is off.
settings-about-security-off = Sicherheitsfixes werden nicht mehr von selbst installiert.

# Said in red under the switch when it is turned off but the Reporting add-on could not delete the reports it keeps; the reason follows.
settings-about-reports-addon-kept = Aus, aber die wartenden Berichte des Reporting-Zusatzes wurden nicht gelöscht.
