# machine translated (Russian), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = Пароль администратора

# Under the heading: whose password the box is for; the person's name comes in.
# SAFETY: needs a human review before it ships
polkit-password-for = Пароль пользователя { $user }

# Button that lets the step go ahead once the password is typed.
# SAFETY: needs a human review before it ships
polkit-allow = Разрешить

# Button that stops the step and closes the question.
# SAFETY: needs a human review before it ships
polkit-cancel = Отмена

# Said when the password typed is not accepted, and the question is asked again.
# SAFETY: needs a human review before it ships
polkit-not-accepted = Неверный пароль. Повторите попытку.

# Name a screen reader speaks for the password question window.
polkit-spoken = Пароль

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] Ещё { $n } запрос ждёт.
        [few] Ещё { $n } запроса ждут.
        [many] Ещё { $n } запросов ждут.
       *[other] Ещё { $n } запроса ждут.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Диски нужен пароль администратора, чтобы сделать снимок перед освобождением места.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Диски нужен пароль администратора, чтобы выключить файл подкачки, пока освобождается место.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Диски нужен пароль администратора, чтобы снова включить файл подкачки.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = Включить автообновление

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = Выключить автообновление

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = Добавить пользователя { $name }
polkit-step-password = Сменить пароль пользователя { $name }
polkit-step-admin-on = Сделать { $name } администратором
polkit-step-admin-off = Лишить { $name } прав администратора
polkit-step-delete = Удалить пользователя { $name } и его файлы
polkit-step-face = Сменить изображение пользователя { $name }
polkit-step-face-remove = Удалить изображение пользователя { $name }
polkit-step-hands-clicker = Оставлять помощь при щелчках включённой при входе в систему
polkit-step-hands-plugin = Сохранить выбор мыши и клавиатуры для { $name }
polkit-step-chip-reseal = Обновить разблокировку диска с помощью чипа
polkit-step-locale = Добавить язык { $name }
polkit-step-locale-remove = Удалить язык { $name }
polkit-step-hostname = Переименовать компьютер в { $name }
polkit-step-apt-refresh = Проверить обновления Debian
polkit-step-apt-upgrade = Обновить пакеты Debian и Trindle
polkit-step-apt-upgrade-named =
    { $count ->
        [one] Обновить пакет Debian { $names } и Trindle
        [few] Обновить { $count } пакета Debian и Trindle: { $names }
        [many] Обновить { $count } пакетов Debian и Trindle: { $names }
       *[other] Обновить { $count } пакета Debian и Trindle: { $names }
    }
polkit-step-apt-upgrade-debian = Обновить пакеты Debian
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Обновить пакет Debian { $names }
        [few] Обновить { $count } пакета Debian: { $names }
        [many] Обновить { $count } пакетов Debian: { $names }
       *[other] Обновить { $count } пакета Debian: { $names }
    }
polkit-step-apt-upgrade-trindle = Обновить Trindle
polkit-step-source-add = Установить { $name }
polkit-step-source-custom = Добавить источник программ { $name }
polkit-step-source-remove = Удалить { $name }
polkit-step-charge-limit-on = Ограничить зарядку до 80%
polkit-step-charge-limit-off = Разрешить зарядку до 100%
polkit-step-boot-menu-shown = Показать меню загрузки
polkit-step-boot-menu-hidden = Скрыть меню загрузки
polkit-step-update-checks-on = Включить проверку обновлений
polkit-step-update-checks-off = Выключить проверку обновлений
polkit-step-security-updates-on = Включить автоматические обновления безопасности
polkit-step-security-updates-off = Выключить автоматические обновления безопасности
polkit-step-radio-wifi = Включить Wi-Fi
polkit-step-radio-bluetooth = Включить Bluetooth
polkit-step-bluetooth-off = Выключить Bluetooth
polkit-step-bluetooth-hide = Скрыть компьютер от других устройств
polkit-step-firewall-sharing-on = Разрешить другим компьютерам доступ к общим папкам
polkit-step-firewall-sharing-off = Запретить другим компьютерам доступ к общим папкам
polkit-step-firewall-on = Включить брандмауэр
polkit-step-firewall-off = Выключить брандмауэр
polkit-step-firewall-plugin = Открыть порты брандмауэра для плагина { $name }
polkit-step-firewall-plugin-close = Закрыть порты брандмауэра плагина { $name }
polkit-step-firewall-port-open = Открыть порт брандмауэра { $name }
polkit-step-firewall-port-close = Закрыть порт брандмауэра { $name }
polkit-step-firmware-update = Обновить прошивку
polkit-step-firmware-update-named = Обновить прошивку: { $names }
polkit-step-tailscale-on = Включить Tailscale
polkit-step-tailscale-off = Выключить Tailscale
polkit-step-remove = Удалить { $name }
polkit-step-install = Установить { $name }
polkit-step-flatpak-on = Установить Flatpak
polkit-step-flatpak-off = Удалить Flatpak и его приложения
polkit-step-wifi-driver-install = Установить драйвер Wi-Fi
polkit-step-dns-on = Включить частный DNS
polkit-step-dns-off = Выключить частный DNS
polkit-step-dns-allow = Больше не блокировать { $name }
polkit-step-dns-block = Снова блокировать { $name }
polkit-step-dns-provider = Использовать { $name } для частного DNS
polkit-step-plugin-catalogue-restart = Перезапустить каталог плагинов
polkit-step-snapshot-create = Сделать снимок
polkit-step-snapshot-delete = Удалить снимок { $name }
polkit-step-snapshot-restore = Восстановить снимок { $name }
polkit-step-snapshot-forget = Удалить систему, сохранённую после восстановления
polkit-step-zram-on = Включить сжатую память
polkit-step-zram-off = Выключить сжатую память
polkit-step-home-snapshots-on = Включить снимки домашней папки
polkit-step-home-snapshots-off = Выключить снимки домашней папки
polkit-step-home-snapshots-keep = Изменить срок хранения снимков домашней папки
polkit-step-home-snapshots-clear = Удалить все снимки домашней папки
polkit-step-split-lock-on = Включить замедление при split lock
polkit-step-split-lock-off = Выключить замедление при split lock
polkit-step-games-drive = Использовать диск для игр
polkit-step-games-drive-forget = Прекратить использование диска для игр
polkit-step-voice-install = Установить Voice
polkit-step-voice-remove = Удалить Voice
polkit-step-voice-tools-remove = Удалить инструменты Voice
polkit-step-mount = Подключить общий ресурс { $name }
polkit-step-unmount = Отключить общий ресурс { $name }
polkit-step-unmount-all = Отключить все общие ресурсы
polkit-step-sharing-setup = Настроить общий доступ к папкам
polkit-step-sharing-password = Сменить пароль общего доступа
polkit-step-read-only-on = Включить защиту системы
polkit-step-read-only-off = Выключить защиту системы
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Изменить настройки системы
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } и ещё { $n }

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = Запустить { $name } от имени администратора
# The live system's installer asking for the password.
polkit-run-installer = Установить Trindle
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = Запустить плагин { $name } от имени администратора
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (запрос от { $asker })
# When only the program that asked is known.
polkit-asked-only-by = Доступ администратора для { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = Входить как { $name } автоматически

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = Больше не входить как { $name } автоматически

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Перенести разблокировку диска на чип

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Задать пароль диска

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Показать код для телефона
polkit-step-chip-repair = Исправить файлы запуска
polkit-step-smb-new = Открыть общую папку на компьютере, который раньше не использовался
polkit-step-smb-outside = Открыть общую папку вне локальной сети
polkit-step-hands-clicker-off = Выключить помощь при щелчках
polkit-step-hands-plugin-drop = Удалить выбор мыши и клавиатуры для { $name }

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = Включить чтение вслух
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = Включить экранную клавиатуру
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = Считать { $name } настоящей клавиатурой или мышью
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = Создать пару с { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Создать пару с клавиатурой { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Создать пару с мышью { $name }
polkit-ask-forget = Убрать { $name }
polkit-pair-code = Набрать на клавиатуре и нажать Enter
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = Сделать компьютер видимым для других устройств
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = Разрешить { $name } управлять клавиатурой, мышью и буфером обмена
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = Разрешить { $name } делить мышь и клавиатуру с другим компьютером
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = Открыть { $name } программам ИИ
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = Пароль
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = Пароль не введён
