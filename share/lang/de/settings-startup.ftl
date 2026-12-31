
# machine translated (German), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Start bei der Anmeldung

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart start anmeldung login hochfahren automatisch verzögerung starten
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] Keine Apps starten bei der Anmeldung.
        [one] { $name } startet bei der Anmeldung.
       *[many]
            { $count ->
                [one] { $count } App startet bei der Anmeldung.
               *[other] { $count } Apps starten bei der Anmeldung.
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }Eine weitere ist ausgeschaltet.
       *[other] { " " }{ $off } weitere sind ausgeschaltet.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = Sofort

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = Nach einer Minute

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = Nach 2 Minuten

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] Nach { $n } Sekunde
       *[other] Nach { $n } Sekunden
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = Verzögerung für { $name }

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Bei der Anmeldung starten

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = Entfernen

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle konnte sie nicht entfernen, deshalb startet sie weiterhin bei der Anmeldung.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Gehört zum System: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = Wurde bei der letzten Anmeldung nicht gestartet: sofort mit Fehler { $code } beendet.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = Wurde bei der letzten Anmeldung nicht gestartet: sofort angehalten.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = Wurde bei der letzten Anmeldung nicht gestartet: Das zugehörige Programm wurde nicht gefunden.

# Red words under the add card when something could not be added.
settings-startup-not-added = Das ließ sich nicht hinzufügen.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = Apps suchen

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Zum Autostart hinzufügen

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle konnte das nicht hinzufügen, weil die App nicht mehr installiert ist.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Ein Programm wählen

# Heading of the line for adding a command.
settings-startup-command = Befehl

# Red words under the command line when nothing was typed.
settings-startup-command-empty = Gib einen Befehl ein oder wähle ein Programm.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Programm wählen

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Nichts startet

# Title of the card listing what starts at login.
settings-startup-list-title = Startet bei der Anmeldung

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } führt aus: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Installierte App wählen

# Name of the button that opens the box for typing a command.
settings-startup-open-command = Befehl eingeben oder Programm wählen

# Heading of the line for adding an installed app.
settings-startup-app-heading = Eine installierte App

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Befehl oder Programm

# Title of the card for adding an app.
settings-startup-add-title = App hinzufügen
