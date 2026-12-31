# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Iniciar no login

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = inicialização iniciar login boot automaticamente executar atraso
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] Nenhum aplicativo inicia no login.
        [one] { $name } inicia no login.
       *[many]
            { $count ->
                [one] { $count } aplicativo inicia no login.
               *[other] { $count } aplicativos iniciam no login.
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }Mais um está desligado.
       *[other] { " " }Mais { $off } estão desligados.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = Na hora

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = Após um minuto

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = Após 2 minutos

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] Após { $n } segundo
        [many] Após { $n } de segundos
       *[other] Após { $n } segundos
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = Atraso para { $name }

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Iniciar no login

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = Remover

# Red words under an app's line when it could not be taken off the list.
# SAFETY: needs a human review before it ships
settings-startup-not-removed = O Trindle não conseguiu removê-lo, então ele ainda inicia no login.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Vem com o sistema: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = Não iniciou no último login: foi encerrado na hora com o erro { $code }.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = Não iniciou no último login: foi interrompido na hora.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = Não iniciou no último login: o programa não foi encontrado.

# Red words under the add card when something could not be added.
settings-startup-not-added = Não foi possível adicioná-lo.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = Buscar aplicativos

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Adicionar à inicialização

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = O Trindle não conseguiu adicioná-lo, porque o aplicativo não está mais instalado.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Escolher um programa

# Heading of the line for adding a command.
settings-startup-command = Comando

# Red words under the command line when nothing was typed.
settings-startup-command-empty = Digite um comando ou escolha um programa.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Escolher programa

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Nada inicia

# Title of the card listing what starts at login.
settings-startup-list-title = Inicia no login

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } executa: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Escolher aplicativo instalado

# Name of the button that opens the box for typing a command.
settings-startup-open-command = Digitar um comando ou escolher um programa

# Heading of the line for adding an installed app.
settings-startup-app-heading = Um aplicativo instalado

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Comando ou programa

# Title of the card for adding an app.
settings-startup-add-title = Adicionar um aplicativo
