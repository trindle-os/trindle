
# machine translated (Spanish), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Iniciar al entrar

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = inicio automático arranque iniciar entrar sesión automáticamente lanzar retraso
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] Ninguna aplicación se inicia al entrar.
        [one] { $name } se inicia al entrar.
       *[many]
            { $count ->
                [one] { $count } aplicación se inicia al entrar.
               *[other] { $count } aplicaciones se inician al entrar.
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }Otra más está desactivada.
       *[other] { " " }{ $off } más están desactivadas.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = De inmediato

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = Tras un minuto

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = Tras 2 minutos

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] Tras { $n } segundo
       *[other] Tras { $n } segundos
       [many] Tras { $n } segundos
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = Retraso para { $name }

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Iniciar al entrar

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = Quitar

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle no pudo quitarla, así que sigue iniciándose al entrar.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Viene con el sistema: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = No se inició en el último inicio de sesión: terminó al instante con el error { $code }.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = No se inició en el último inicio de sesión: se detuvo al instante.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = No se inició en el último inicio de sesión: no se encontró su programa.

# Red words under the add card when something could not be added.
settings-startup-not-added = No se pudo añadir.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = Buscar aplicaciones

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Añadir al inicio

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle no pudo añadirla, porque la aplicación ya no está instalada.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Elegir un programa

# Heading of the line for adding a command.
settings-startup-command = Comando

# Red words under the command line when nothing was typed.
settings-startup-command-empty = Escribe un comando o elige un programa.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Elegir programa

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Nada se inicia

# Title of the card listing what starts at login.
settings-startup-list-title = Se inicia al entrar

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } ejecuta: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Elegir aplicación instalada

# Name of the button that opens the box for typing a command.
settings-startup-open-command = Escribe un comando o elige un programa

# Heading of the line for adding an installed app.
settings-startup-app-heading = Una aplicación instalada

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Comando o programa

# Title of the card for adding an app.
settings-startup-add-title = Añadir una aplicación
