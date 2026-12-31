
# machine translated (Swahili), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Kuanza ukiingia

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot anza ingia kiotomatiki washa kuchelewa
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] Hakuna programu zinazoanza wakati wa kuingia.
        [one] { $name } huanza wakati wa kuingia.
       *[many]
            { $count ->
                [one] Programu { $count } huanza wakati wa kuingia.
               *[other] Programu { $count } huanza wakati wa kuingia.
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }Nyingine moja imezimwa.
       *[other] { " " }Nyingine { $off } zimezimwa.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = Mara moja

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = Baada ya dakika moja

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = Baada ya dakika 2

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] Baada ya sekunde { $n }
       *[other] Baada ya sekunde { $n }
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = Kuchelewesha kwa { $name }

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Anza wakati wa kuingia

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = Ondoa

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle haikuweza kuiondoa, kwa hiyo bado inaanza ukiingia.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Inakuja na mfumo: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = Haikuanza wakati wa kuingia mara ya mwisho: iliisha mara moja kwa hitilafu { $code }.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = Haikuanza wakati wa kuingia mara ya mwisho: ilisimamishwa mara moja.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = Haikuanza wakati wa kuingia mara ya mwisho: programu yake haikupatikana.

# Red words under the add card when something could not be added.
settings-startup-not-added = Haikuweza kuongezwa.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = Tafuta programu

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Ongeza kwenye kuanza

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle haikuweza kuiongeza, kwa sababu programu haipo tena kwenye kompyuta.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Chagua programu

# Heading of the line for adding a command.
settings-startup-command = Amri

# Red words under the command line when nothing was typed.
settings-startup-command-empty = Andika amri, au chagua programu.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Chagua programu

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Hakuna kinachoanza

# Title of the card listing what starts at login.
settings-startup-list-title = Inaanza ukiingia

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } inaendesha: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Chagua programu iliyowekwa

# Name of the button that opens the box for typing a command.
settings-startup-open-command = Andika amri, au chagua programu

# Heading of the line for adding an installed app.
settings-startup-app-heading = Programu iliyowekwa

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Amri au programu

# Title of the card for adding an app.
settings-startup-add-title = Ongeza programu
