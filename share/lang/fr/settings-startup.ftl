# machine translated (French), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Démarrage à la connexion

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = démarrage automatique autostart connexion session lancer lancement amorçage retard délai
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] Aucune application ne démarre à la connexion.
        [one] { $name } démarre à la connexion.
       *[many]
            { $count ->
                [one] { $count } application démarre à la connexion.
               *[other] { $count } applications démarrent à la connexion.
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }Une autre est désactivée.
       *[other] { " " }{ $off } autres sont désactivées.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = Tout de suite

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = Après une minute

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = Après 2 minutes

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] Après { $n } seconde
       *[other] Après { $n } secondes
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = Délai pour { $name }

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Démarrer à la connexion

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = Retirer

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle n'a pas pu la retirer, elle démarre donc toujours à la connexion.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Fourni avec le système : { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = N’a pas démarré à la dernière connexion : arrêt immédiat avec l’erreur { $code }.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = N’a pas démarré à la dernière connexion : l’exécution a été interrompue aussitôt.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = N’a pas démarré à la dernière connexion : son programme est introuvable.

# Red words under the add card when something could not be added.
settings-startup-not-added = Impossible de l'ajouter.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = Rechercher des applications

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Ajouter au démarrage

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle n'a pas pu l'ajouter, car l'application n'est plus installée.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Choisir un programme

# Heading of the line for adding a command.
settings-startup-command = Commande

# Red words under the command line when nothing was typed.
settings-startup-command-empty = Saisissez une commande, ou choisissez un programme.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Choisir un programme

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Rien ne démarre

# Title of the card listing what starts at login.
settings-startup-list-title = Démarre à la connexion

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } exécute : { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Choisir une application installée

# Name of the button that opens the box for typing a command.
settings-startup-open-command = Saisir une commande, ou choisir un programme

# Heading of the line for adding an installed app.
settings-startup-app-heading = Une application installée

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Commande ou programme

# Title of the card for adding an app.
settings-startup-add-title = Ajouter une application
