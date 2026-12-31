# machine translated (Russian), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Запуск при входе

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot automatically launch delay автозапуск запуск вход автоматически загрузка задержка
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] При входе не запускается ни одно приложение.
        [one] { $name } запускается при входе.
       *[many]
            { $count ->
                [one] { $count } приложение запускается при входе.
                [few] { $count } приложения запускаются при входе.
                [many] { $count } приложений запускаются при входе.
               *[other] { $count } приложения запускаются при входе.
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }Ещё одно выключено.
        [few] { " " }Ещё { $off } выключены.
        [many] { " " }Ещё { $off } выключены.
       *[other] { " " }Ещё { $off } выключены.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = Сразу

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = Через минуту

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = Через 2 минуты

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] Через { $n } секунду
        [few] Через { $n } секунды
        [many] Через { $n } секунд
       *[other] Через { $n } секунды
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = Задержка для { $name }

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Запускать при входе

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = Убрать

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle не смог убрать его, поэтому он по-прежнему запускается при входе.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Входит в систему: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = Не запустилось при последнем входе: сразу завершилось с ошибкой { $code }.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = Не запустилось при последнем входе: работа была сразу остановлена.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = Не запустилось при последнем входе: программа не найдена.

# Red words under the add card when something could not be added.
settings-startup-not-added = Не удалось добавить.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = Поиск приложений

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Добавить в автозапуск

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle не смог добавить его, потому что приложение больше не установлено.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Выбрать программу

# Heading of the line for adding a command.
settings-startup-command = Команда

# Red words under the command line when nothing was typed.
settings-startup-command-empty = Введите команду или выберите программу.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Выбор программы

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Ничего не запускается

# Title of the card listing what starts at login.
settings-startup-list-title = Запускается при входе

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } выполняет: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Выбрать установленное приложение

# Name of the button that opens the box for typing a command.
settings-startup-open-command = Ввести команду или выбрать программу

# Heading of the line for adding an installed app.
settings-startup-app-heading = Установленное приложение

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Команда или программа

# Title of the card for adding an app.
settings-startup-add-title = Добавить приложение
