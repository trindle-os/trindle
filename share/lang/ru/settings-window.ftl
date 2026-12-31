# machine translated (Russian), not yet reviewed by a person.

# Title of the Settings window, spoken by a screen reader and shown in the window list.
settings-window-title = Настройки

# Typing box at the top of the Settings side bar; it filters the pages.
settings-window-search = Поиск по настройкам

# Small grey heading over the side bar's first group of pages: how it looks and sounds.
settings-window-group-personal = Личное

# Small grey heading over the side bar's group of pages for the computer's parts.
settings-window-group-devices = Устройства

# Small grey heading over the side bar's group of pages for networks.
settings-window-group-network = Сеть

# Small grey heading over the side bar's group of pages for the system.
settings-window-group-system = Система

# Small grey heading over the side bar's last group of pages: about Trindle, thanks and help.
settings-window-group-about = О системе

# Small grey heading over pages a search finds that are in the Apps program.
settings-window-in-apps = В «Приложениях»

# Small grey heading over the row a search finds that opens the Folders program's settings.
settings-window-in-folders = В Folders

# The side bar row that opens the Folders program at its own settings.
settings-window-in-folders-name = Собственные настройки Folders

# Words the Settings search matches the Folders settings row by, in lower case, separated by spaces.
settings-window-in-folders-keywords =
    папки файлы файловый менеджер начало панель домашняя недавние диски usb флешка sd карта подключено открыть извлечь список окончания расширения имена галочки флажки выбор выделение строки компактный обычный просторный

# The side bar row, found by a search, that opens Apps at the Flatpak switch.
settings-window-flatpak-name = Flatpak

# Words the Settings search matches the Flatpak row by, in lower case, separated by spaces.
settings-window-flatpak-keywords = flathub приложения программы источники установка удаление включить выключить steam

# Quiet line in the side bar when a search finds no page.
settings-window-no-page = Подходящих страниц нет. Попробуйте слово покороче или загляните в справку.

# Printed in a terminal by trindle-settings --themes for a theme that cannot be used; id is its short name, name its full name, why the reason.
settings-window-theme-refused = {"  "}{ $id }  { $name } (нельзя использовать: { $why })

# Printed in a terminal when trindle-settings --theme is given no theme name.
settings-window-theme-name = Укажите имя темы, например: trindle-settings --theme default

# Printed in a terminal after trindle-settings --theme worked; theme is the theme's name.
settings-window-theme-now = Теперь используется тема { $theme }.

# The name printed for the built-in theme in the line above.
settings-window-theme-own = собственная тема Trindle

# Printed in a terminal when the theme could not be chosen; error says why and ends with a full stop.
settings-window-themes-list = { $error } Чтобы увидеть список, выполните trindle-settings --themes.

# Printed in a terminal when trindle-settings --keys is not given the word default.
settings-window-keys-how = Чтобы вернуть все клавиши и кнопки в обычное состояние, выполните: trindle-settings --keys default

# Printed in a terminal after every key and button was put back.
settings-window-keys-back = Все клавиши и кнопки возвращены в обычное состояние.

# Printed in a terminal when the keys could not be put back; error says why.
settings-window-keys-failed = Не удалось вернуть клавиши: { $error }
