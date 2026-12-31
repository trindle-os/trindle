# machine translated (Russian), not yet reviewed by a person.

# Tip and name of the round button that closes or puts away a ring panel, a notice or a battery card.
ring-close = Закрыть

# Tip and name of a button that opens what is shown (a notification's drive, a notification's program).
ring-open = Открыть

# Said in the middle of the ring when Close is chosen on a plugin's icon and none of its windows are open.
ring-plugin-not-open = Нечего закрывать

# Name of the line or button that opens Settings from the ring (plugin menus, the ring's own tools).
ring-settings = Настройки


# Line of a plugin's tray icon menu that shows its floating button again after it was closed.
ring-float-show = Показать кнопку

# Button of the small window a plugin's menu line opens to ask for words: runs the line with the words typed.
ring-float-ask-save = Сохранить

# Button of the same window: shuts it and runs nothing.
# SAFETY: needs a human review before it ships
ring-float-ask-cancel = Отмена

# First line of the ring's --help, printed in a terminal.
ring-cli-usage = Использование:

# Second line of the ring's --help, printed in a terminal: the command and where options go; the command's name is filled in.
ring-cli-command = { $program } [ПАРАМЕТР…]

# Line of the ring's --help, printed in a terminal, above the list of options.
ring-cli-options = Параметры:

# Help for the ring's --say option, printed in a terminal.
ring-cli-say = Выполнить голосовую команду из текста, без микрофона

# Help for the ring's --background option, printed in a terminal.
ring-cli-background = Запустить незаметно, чтобы первое открытие было мгновенным

# Help for the ring's --show-desktop option, printed in a terminal.
ring-cli-show-desktop = Скрыть все окна, чтобы показать рабочий стол, или вернуть их (Super+D)

# Help for the ring's --listen option, printed in a terminal.
ring-cli-listen = Открыть кольцо сразу в режиме ожидания голосовой команды, как это делает сочетание клавиш
# Help for the ring's --listen option, printed in a terminal.
# Shown instead of ring-cli-listen when the desktop has the bar.
ring-cli-listen-bar = Открыть меню панели сразу в режиме ожидания голосовой команды, как это делает сочетание клавиш

# Help for the ring's --all option, printed in a terminal.
ring-cli-all = Открыть кольцо со всеми приложениями вокруг
# Help for the ring's --all option, printed in a terminal.
# Shown instead of ring-cli-all when the desktop has the bar.
ring-cli-all-bar = Открыть меню панели со всеми приложениями

# Help for the ring's --power option, printed in a terminal.
ring-cli-power = Открыть питание кольца: выход из системы, перезагрузка и выключение
# Help for the ring's --power option, printed in a terminal.
# Shown instead of ring-cli-power when the desktop has the bar.
ring-cli-power-bar = Открыть питание панели: выход из системы, перезагрузка и выключение

# Help for the ring's --favourites option, printed in a terminal.
ring-cli-favourites = Открыть страницу избранного в параметрах

# Help for the ring's --restyle option, printed in a terminal.
ring-cli-restyle = Сразу применить новый вид из параметров (светлый или тёмный, или новый цвет акцента)

# Help for the ring's --corners option, printed in a terminal.
ring-cli-corners = Снова настроить сенсорные точки в верхних углах

# Help for the ring's --notes option, printed in a terminal.
ring-cli-notes = Перевести управление с клавиатуры на уведомления на экране (Super+N)

# Help for the ring's --float option, printed in a terminal.
ring-cli-float = Перевести управление с клавиатуры на плавающую кнопку плагина, затем на следующую (Super+B)

# Error printed in a terminal when the ring is given an option it does not know.
ring-cli-unknown = неизвестный параметр { $option }

# Error printed in a terminal when --say is given no words.
ring-cli-missing-say = для --say не указан аргумент
# Error printed in a terminal when --say or --listen is run other than by a keyboard shortcut.
ring-cli-key-only = --say и --listen работают только при запуске сочетанием клавиш

# Tip of the round button on an app's menu that removes the app.
# SAFETY: needs a human review before it ships
ring-uninstall = Деинсталлировать

# Line that replaces the uninstall button while the app is being removed.
# SAFETY: needs a human review before it ships
ring-uninstalling = Деинсталляция

# Line that replaces the uninstall button once the app is removed.
# SAFETY: needs a human review before it ships
ring-uninstalled = Деинсталлировано

# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
ring-take-off = Убрать из кольца
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
# Shown instead of ring-take-off when the desktop has the bar.
ring-take-off-bar = Убрать с панели

# Line that replaces that button while the app is being taken off the ring.
ring-taking-off = Убираем

# Line that replaces that button once the app is off the ring.
ring-taken-off = Убрано

# Name of the ring's round button that opens Apps.
ring-tool-apps = Приложения

# Name of the ring's round button that opens Activity.
ring-tool-activity = Активность

# Name of the ring's round button that opens Drives.
ring-tool-drives = Диски

# Name of the ring's round button that takes a screenshot.
ring-tool-screenshot = Снимок экрана

# Name of the ring's round button that opens the clipboard page.
ring-tool-clipboard = Буфер обмена

# Name of the ring's round button that opens the notifications page.
ring-tool-notifications = Уведомления

# Name of the ring's round button that starts the magnifier.
ring-tool-magnifier = Лупа

# Name of the ring's round button that picks a colour from the screen.
ring-tool-eye-dropper = Пипетка

# Name of the ring's round button that opens the report a problem window.
ring-tool-report = Сообщить о проблеме или оставить отзыв

# Line in the ring when the item that was pressed is not there any more.
ring-gone = Этого больше нет.

# Line in the ring when nothing could open the item that was pressed.
ring-could-not-open = Trindle не может это открыть.

# Line in the ring while it listens to a spoken command.
ring-listening = Слушаю… Произнесите команду.

# Line in the ring while it works out what was said.
ring-working-out = Обработка…

# Answer to the spoken command to close windows when none are open.
ring-nothing-to-close = Нечего закрывать

# Answer to the spoken question what the time is: the time as 24 hour clock, then the weekday, day and month.
ring-voice-time = Сейчас { $time }, { $date }

# Answer to the spoken command to change brightness when the screen has no brightness control.
ring-brightness-fixed = Яркость нельзя изменить из кольца
# Answer to the spoken command to change brightness when the screen has no brightness control.
# Shown instead of ring-brightness-fixed when the desktop has the bar.
ring-brightness-fixed-bar = Яркость нельзя изменить из панели

# Answer to the spoken command for the on-screen keyboard when it is not installed.
ring-keyboard-missing = Экранная клавиатура не установлена

# Screen reader name of the ring of open windows.
ring-open-windows = Открытые окна

# Tip of the button on a window's menu that brings a minimised window back.
ring-window-restore = Восстановить

# Tip of the button on a window's menu that minimises it.
ring-window-minimise = Свернуть

# Tip of the button on a window's menu that brings a maximised window back to its size.
ring-window-restore-size = Вернуть размер

# Tip of the button on a window's menu that maximises it.
ring-window-maximise = Развернуть

# Tip of the button on a window's menu that moves the window to another desktop; { $n } is that desktop's number.
ring-window-move-desktop = Переместить на рабочий стол { $n }
# Tip of the marked button on a window's menu for the desktop the window is on; { $n } is its number.
ring-window-on-desktop = На рабочем столе { $n }
# Tip of the ring's desktops button; { $n } is the desktop showing and { $count } how many there are.
ring-desktops = Рабочий стол { $n } из { $count }
# Tip of a button in the ring's card of desktops that goes to that desktop; { $n } is its number.
ring-desktop-go = Перейти на рабочий стол { $n }
# Tip of the button on a window's menu that stops a program that does not answer.
# SAFETY: needs a human review before it ships
ring-window-force-close = Принудительно закрыть

# Name and screen reader name of the button in the ring that shows every app.
ring-all-apps = Все приложения
ring-bar-letters = Приложения по первой букве

# Name of the ring's round button that opens the power page.
ring-power = Питание

# Screen reader description of the ring's power button.
ring-power-spoken = Выйти, перезагрузить или выключить

# Screen reader name of the ring's results while something is typed.
ring-finding = Поиск: { $typed }

# Screen reader name of the time and date in the middle of the ring; pressing it opens Settings, Date and time.
ring-date-time = Дата и время

# Tip of the button on an app's menu that opens another window of an app already running.
ring-new-window = Новое окно

# Tip of the button on an app's menu that closes its windows.
ring-close-window =
    { $n ->
        [one] Закрыть окно
        [few] Закрыть все { $n } окна
        [many] Закрыть все { $n } окон
       *[other] Закрыть все { $n } окна
    }

# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
ring-star-unpin = Открепить от кольца
# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
# Shown instead of ring-star-unpin when the desktop has the bar.
ring-star-unpin-bar = Открепить от панели

# Tip of the star on the menu of a favourite app: removes it from the favourites.
ring-star-remove = Убрать из избранного

# Tip of the star on the menu of an app: adds it to the favourites.
ring-star-add = Добавить в избранное

# Screen reader name of the red button that shows why an uninstall failed.
ring-not-done = Показать причину

# Note on an app's menu when the middle of the ring has no room for another favourite; the number is how many it holds.
ring-middle-full = Достигнут максимум: { $n } избранных

# Choice on the ring's power page: lock the screen.
ring-power-lock = Заблокировать

# Choice on the ring's power page: start the screensaver.
ring-power-screensaver = Заставка

# Choice on the ring's power page: put the computer to sleep.
ring-power-suspend = Сон

# Choice on the ring's power page: hibernate.
ring-power-hibernate = Гибернация

# Choice on the ring's power page: log out.
# SAFETY: needs a human review before it ships
ring-power-log-out = Выйти

# Choice on the ring's power page: restart the computer.
# SAFETY: needs a human review before it ships
ring-power-restart = Перезагрузить

# Choice on the ring's power page: turn the computer off.
# SAFETY: needs a human review before it ships
ring-power-shut-down = Выключить

# Line in the ring when a spoken or typed power choice needs a click to confirm.
# SAFETY: needs a human review before it ships
ring-power-only-click = Щёлкните, чтобы подтвердить.

# Line in the ring when something other than the person tried to shut the computer down.
ring-power-only-own = Выключите компьютер мышью или клавиатурой самого компьютера.

# Line in the ring when the power page closed because a program pressed a key.
# SAFETY: needs a human review before it ships
ring-power-closed = Страница питания закрылась, потому что программа отправила нажатие клавиши.

ring-startup-add = Запускать при входе

ring-startup-remove = Не запускать при входе

# Help for the option that opens the shortcut list, or closes it when it is showing.
ring-cli-shortcuts = Показать или скрыть список быстрых клавиш (Super и K, если не изменено в «Настройках»)

# Tip on the app menu's red button when removing the app did not work.
ring-uninstall-failed = Не удалось деинсталлировать приложение.

# Shorter name of the Sound and video piece of All apps, for when the full name does not fit along it.
ring-category-media-short = Звук

# Line in the ring when a spoken command, such as turning the sound down, did not work.
ring-voice-failed = Не удалось выполнить команду.

# Said under the ring when sleep, log out, restart or shut down is pressed while Trindle is being installed.
ring-power-installing = Идёт установка Trindle. Подождите, пока она закончится.

# Help for the option that moves the keyboard onto the bar.
ring-cli-bar = Перевести управление с клавиатуры на панель, когда она используется (Super+T)

# Screen reader name of the bar.
ring-bar = Панель

# Choice on the right click of a tool in the bar's tools list: take it out of the list.
ring-bar-hide = Скрыть

# Tip and screen reader name of the bar button with a spanner, which opens the list of tools; also the list's name.
ring-bar-tools = Инструменты
# Choice on the right click of a hidden tool in the bar's tools list: list it again.
ring-bar-unhide = Показать
# Tip of the eye at the top of the bar's tools list, which shows the hidden tools too, greyed; and while they show.
ring-bar-eye-on = Показать скрытые
ring-bar-eye-off = Скрыть скрытые
# Said by the screen reader after the name of a hidden tool in the bar's tools list.
ring-bar-hidden-said = скрыт

# Tip and screen reader name of the bar button with a star and a list, which opens the list of every favourite; also the list's name.
ring-bar-favourites = Избранное
# Tip of the button at the head of a favourite's menu with the bar: keep it on the bar as an icon, or take it off (it stays a favourite).
ring-bar-keep = Оставить на панели
ring-bar-take-off = Убрать с панели
# Said by the screen reader after the name of a favourite kept on the bar, in the favourites list.
ring-bar-kept-said = на панели
# Red line above the bar when a tool was hidden or put back but the choice could not be saved, so the strip is as it was.
ring-bar-tools-not-kept = Не сохранено. Панель осталась прежней.

# Choice on the menu of a tray icon the bar does not show: put it back on the bar.
ring-bar-add = Показать

# Said by the screen reader after a window's title on the bar, parted by commas: the window is in front, put away, or asking to be looked at.
ring-bar-window-front = на переднем плане

ring-bar-window-minimised = свёрнуто

ring-bar-window-attention = требует внимания

# Tip of the button at the end of the bar's windows when they do not all fit; it opens the rest.
ring-bar-more-windows =
    { $count ->
        [one] Ещё { $count } окно
        [few] Ещё { $count } окна
        [many] Ещё { $count } окон
       *[other] Ещё { $count } окна
    }

# Screen reader name of the clock on the bar: the time, then the date.
ring-bar-clock = { $time }, { $date }

# Screen reader name of the bar's menu of apps.
ring-bar-menu = Приложения

# Tip of the app menu button that starts the app on the second graphics card; shown only on a computer with two.
ring-other-gpu = Использовать другую видеокарту
ring-layout = Раскладка: { $name }
