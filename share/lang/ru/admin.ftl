# machine translated (Russian), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = Такое имя для входа использовать нельзя.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = Слишком длинное имя для входа.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = Человека с именем { $name } нет.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = «{ $name }» - системная учётная запись, поэтому Trindle не стала её менять.

# Red words in Settings when no password reached the helper that sets it.
# SAFETY: needs a human review before it ships
admin-password-none = Пароль не передан.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
# SAFETY: needs a human review before it ships
admin-password-short =
    { $n ->
        [one] Пароль должен содержать не менее { $n } символа.
        [few] Пароль должен содержать не менее { $n } символов.
        [many] Пароль должен содержать не менее { $n } символов.
       *[other] Пароль должен содержать не менее { $n } символа.
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = В пароле не может быть перевода строки.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = «{ $name }» уже существует.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-only-admin = «{ $name }» - единственный администратор, поэтому должен остаться администратором.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = Нельзя удалить учётную запись, в которую выполнен вход.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-delete-picture-kept = Учётная запись «{ $name }» удалена, но Trindle не удалось убрать картинку для экрана входа: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = Слишком большая картинка.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = Эта картинка создана не Trindle.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle не удалось дать экрану входа доступ к папке с картинками: { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = Это не название языка.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Не удалось прочитать список языков Debian: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Язык «{ $code }» неизвестен Debian.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = В имени компьютера можно использовать только буквы, цифры и дефисы. Оно может быть не длиннее 63 знаков и не должно начинаться или заканчиваться дефисом.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = Ограничение заряда пока включено, но пропадёт после выключения компьютера: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = Зарядка до полной пока включена, но ограничение вернётся при следующем запуске компьютера: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-sharing-still-on = Другие компьютеры всё ещё могут подключаться, потому что не удалось выключить общий доступ: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = Это не идентификатор плагина.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = Такого пользователя нет.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = У этого пользователя нет папки.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Не удалось сохранить список разрешённых плагинов: { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = Такого плагина нет.

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = Ничего не обновлено: не удалось узнать, какая версия Trindle стоит на этом компьютере, поэтому обновление самой Trindle нельзя было исключить.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = Установка обновлений

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = Ожидание нескольких минут после последнего обновления

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = Наведение порядка

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Установка Trindle

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = Это не имя пакета.

# Red words when the package to remove is not installed.
admin-package-not-installed = Этот пакет не установлен.

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = Это устройство неизвестно fwupd.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle не может определить, кто попросил включить Tailscale.

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = Блокировка не запустилась вовремя.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = Блокировка выключена не полностью: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Не удалось вернуть на место { $path }: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = Это не название сайта.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = Такого сервера нет.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } остановился, не получив всего нужного, поэтому работа не завершена: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } завершился с ошибкой.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-file-not-removed = Trindle не удалось удалить { $path }: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = Ничего не изменено, потому что не удалось прочитать { $path }: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
# SAFETY: needs a human review before it ships
admin-undone-failed = { $why } Вернуть всё, как было, тоже не удалось: { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = Такого срока нет среди вариантов.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle не может найти снимки домашней папки.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = На месте папки для снимков домашней папки находится файл.

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle не может определить, кто просил.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = Работает только через pkexec.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = Это не имя компьютера.

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = Это не имя общей папки.

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = Это не адрес компьютера.

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = Это не путь к общей папке.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = Здесь можно закрыть только свои общие папки.

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = Там не открыта ни одна общая папка.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Что-то изменилось в { $path } после настройки Trindle, поэтому там ничего не подключено.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } изменено после настройки Trindle.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = Открыто слишком много общих папок.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } не установлен. Он входит в пакет Debian «{ $package }».

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle не удалось прочитать данные для входа.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle не удалось прочитать, что смонтировано: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = Программа ещё использует что-то в папке. Закройте программу и повторите попытку.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = Тот компьютер не отвечает. Общая папка закроется при выходе из системы.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = Для компьютера вне локальной сети требуется пароль администратора.

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = Это не номер пользователя.

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle не удалось создать группу sambashare.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Загрузка Samba

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = Настройка общего доступа

# Red words in Settings when a sharing password is set before sharing is set up.
admin-sharing-not-set-up = Общий доступ ещё не настроен. Сначала откройте доступ к папке.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = Компьютер всё ещё виден в сети: { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = Это не номер снимка.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = Создан в настройках

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Не удалось определить, на каком диске стоит система.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = Система находится не в отдельном подтоме Btrfs, поэтому её нельзя заменить снимком.

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Не удалось получить ключ подписи с { $url }.

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = По этому адресу получен не ключ подписи.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = Ключ подписи с { $url } не совпадает с известным ключом. Ничего не добавлено.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = Ничего не изменено, потому что файл { $path } не читается: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = Получение ключа подписи

# Second line of the progress while a source is added.
admin-step-adding-source = Добавление источника и чтение его списка

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle не удалось использовать источник. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Не удалось использовать источник, поэтому он снова удалён. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-tailscale-operator = «{ $user }» пока не может включать и выключать его: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = не удалось запустить для «{ $user }»: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-claude-kvm = «{ $user }» не удалось разрешить использовать виртуальные машины, которые нужны для Cowork: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-docker = «{ $user }» не удалось разрешить использовать его без пароля: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = «{ $name }» установлен, но Trindle не удалось завершить его настройку: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = Установка

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = Это не один из готовых источников.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = «{ $name }» не предназначен для такого типа компьютера ({ $arch }).

# Last line of the progress while a program is installed.
admin-step-setting-up = Настройка

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = Каждый адрес должен быть обычным веб-адресом, который начинается с https://.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = Набор (suite) и компоненты должны быть простыми словами.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = Это не имя пакета.

# First line of the progress while a source and its program are taken away.
admin-step-removing = Удаление

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = Повторное чтение списков

# Red words in Apps when the source to remove was not added by Trindle.
# SAFETY: needs a human review before it ships
admin-source-not-ours = Здесь удаляются только источники, добавленные Trindle.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = Источник всё ещё на месте: { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = Снимка { $n } нет на диске.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-not-ready = Ничего не изменено, потому что не удалось подготовить снимок. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-aside = Не удалось отложить в сторону текущую систему: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-stranded = Текущая система теперь называется { $aside }, а не { $sub }, и компьютер не запустится, пока ей снова не вернут имя { $sub }: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-snapshots-across = Не удалось перенести снимки: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-in-place = Не удалось установить снимок на место: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Не удалось обновить список отложенных систем: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
admin-restore-not-removed = Trindle не удалось удалить: { $names }.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = Удалено, больше не нужно: { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = Установлены не все обновления. Отложены: { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = Отключено: { $feature }, потому что драйвер ({ $driver }, DKMS) пока не собирается для нового ядра Linux.

admin-driver-off = Драйвер ({ $driver }, DKMS) пока не собирается для нового ядра Linux. Функции, которым он нужен, отключены.

# Said once after the drivers that are off.
admin-driver-off-rest = Ядро и остальные обновления установлены.

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = виртуальная камера

admin-language-in-use = На языке { $code } запускается компьютер, поэтому его нельзя удалить.

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = Нет замедления split-lock, которое можно отключить.

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Этот накопитель не найден или на нём находится система.

# The drive could not be closed where it was open.
admin-games-drive-busy = Накопитель используется. Закройте всё, что на нём открыто, и попробуйте снова: { $why }

# Another software change has the read-only system open.
admin-system-busy = Сейчас выполняется другое изменение программ. Попробуйте снова, когда оно закончится.

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = Ничего не изменено, потому что систему не удалось разблокировать: { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle не удалось снова заблокировать систему. Она будет заблокирована при следующем запуске: { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Не удалось оставить /usr/local доступным для записи: { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = Запускать может только root, и не через pkexec.

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Нужна Btrfs.

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = Снимок установлен, и компьютер запускается с него. Trindle не удалось закончить уборку старой системы, попытка повторится при следующем запуске компьютера: { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = Можно открыть не более { $most } портов.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Не удалось сохранить список открытых портов: { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = Брандмауэр всё ещё включён: { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = Плагин теперь просит другие сетевые порты, не те, что были разрешены. Разрешите его снова, чтобы открыть их.

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = Программу можно добавить только для того человека, который об этом просит.

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = Только что другое восстановление заняло это имя. Подождите несколько секунд и попробуйте ещё раз.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle не удалось отключить { $path }: { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
        [one] { $n } общая папка не ответила, поэтому осталась подключённой. Она отключится при выключении компьютера.
        [few] { $n } общие папки не ответили, поэтому остались подключёнными. Они отключатся при выключении компьютера.
        [many] { $n } общих папок не ответили, поэтому остались подключёнными. Они отключатся при выключении компьютера.
       *[other] { $n } общей папки не ответили, поэтому остались подключёнными. Они отключатся при выключении компьютера.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle не удалось отключить файл подкачки { $path }: { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle не удалось снова включить файл подкачки { $path }: { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } не входит в файлы подкачки системы.

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle не будет использовать файл подкачки { $path }: { $why } могут изменить или прочитать другие.

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle не удалось найти, где теперь файл подкачки. Выход из гибернации может не сработать.

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = Гибернация снова заработает после перезагрузки.

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = Чип уже настраивается. Дождитесь окончания.

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = Неверный пароль диска.

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = Слишком много неверных паролей. Подождите минуту и повторите.

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = При последнем запуске чип разблокировал диск, делать ничего не нужно.

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = Диск изменился с запуска компьютера. Перезагрузитесь и повторите.

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = Чип безопасности не найден. Включите его в BIOS и повторите.

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = Программа clevis, которая настраивает чип, не установлена.

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = На диске нет места для ещё одного ключа.

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = Чип не удалось настроить. Диск по-прежнему открывается паролем.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = Файлы запуска изменились вне обновления, поэтому чип не настроен.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = Этот запуск не использовал текущие файлы запуска. Перезагрузите компьютер и повторите попытку.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = BIOS загружает драйвер или программу с диска до Trindle, поэтому чип не настроен. Отключите это в BIOS, затем перезагрузите компьютер.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = Это не обычный запуск Trindle, поэтому чип не настроен. Диск по-прежнему открывается паролем.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = Безопасная загрузка выключена, поэтому чип не настроен. Включите её в BIOS, затем перезагрузите компьютер.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Ключи Secure Boot изменились, поэтому чип не настроен.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = Чип больше не открывает диск, поэтому забытый пароль нельзя заменить.


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = Меню загрузки нельзя изменить, пока компьютер работает из снимка. Сначала перезапустите его обычным способом.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = Нет меню загрузки, которое может изменить Trindle.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = Меню загрузки уже изменяется. Повторите попытку через минуту.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle не удалось сохранить выбор меню загрузки: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = Создание меню загрузки заняло слишком много времени, поэтому всё осталось как было.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle не удалось создать меню загрузки: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = Не установлено, потому что это удалило бы { $list }.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = Этого нет среди дополнений.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = Не удалено, потому что вместе с этим удалились бы и { $list }.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = Не удалось удалить { $place }: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = Домашняя папка { $name } не принадлежит этой учётной записи, поэтому данные Flatpak в ней оставлены.

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = Не удалось открыть домашнюю папку { $name }, поэтому данные Flatpak в ней оставлены: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = Копии драйвера Wi-Fi нет на компьютере.

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = Не установлено, потому что { $path } могли изменить.

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = Не установлено, потому что копия драйвера Wi-Fi повреждена.

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = Не установлено, потому что дополнительно понадобились бы { $list } из интернета.

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = Копия драйвера Wi-Fi предназначена для другого ядра Linux. Подключите кабель или телефон по USB, затем откройте «Ещё».

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Драйвер Wi-Fi не удаётся собрать для текущего ядра, поэтому он снова удалён.

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = При включённом Secure Boot драйвер работает только после установки Trindle. Установите Trindle, затем установите драйвер уже там.

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = Используйте только буквы и цифры, не больше 64.

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = Ключа драйвера нет на компьютере. Сначала установите драйвер.

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = Нет сжатой памяти, которую может изменить Trindle.

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = Не удалось включить сжатую память: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = Не удалось выключить сжатую память: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = Обновление безопасности всё ещё устанавливалось через { $seconds } с, поэтому компьютер выключился, не дожидаясь дольше.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Приложения Flatpak запущены: { $list }. Сначала закрыть их, затем выключить Flatpak.

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = Эти пакеты не были на компьютере до установки Flatpak и остались: { $list }.

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Не удалось прочитать список пакетов, сохранённый до установки Flatpak, поэтому оставшееся не проверено: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = внутри подключён диск или общая папка

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = Ничего не обновлено. Не удалось прочитать источники обновлений.

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = PIN-код должен содержать от 6 до 12 цифр.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } не может входить в систему, поэтому Trindle ничего не изменил.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = Не удалось включить автоматический вход. Настройки экрана входа отсутствуют.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = Автоматический вход уже настроен другим способом, поэтому Trindle ничего не изменил.

admin-cache-changed = Файлы в { $path } изменились во время копирования, поэтому ничего не перемещено.
admin-cache-kept = { $path } сохранена: не всё из неё есть в новой папке.
admin-cache-refused = { $path } оставлена как есть: это ссылка, точка монтирования или не собственная папка пользователя.
admin-cache-failed = Кэш пользователя { $name } не преобразован в подтом: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = Неверный PIN-код.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = Новый пароль работает. Старый удалить не удалось.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = Файлы запуска не совпадают с установленными пакетами, поэтому ничего не исправлено.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = В резервной папке запуска находится загрузчик другой системы, поэтому ничего не исправлено.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = BIOS первым запускает не Trindle, поэтому ничего не исправлено.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = BIOS загружает драйвер или программу с диска раньше Trindle, поэтому ничего не исправлено.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = Файлы запуска нельзя исправить из снимка. Сначала перезапустите компьютер обычным способом.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = Для компьютера, который раньше не использовался, требуется пароль администратора.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = Устройство изменилось после показа. Пара не создана.

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = Единственная подключённая клавиатура. Сначала подключите другую клавиатуру.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = Сначала переведите устройство в режим сопряжения. Ничего не удалено.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = Нет экрана для показа кода сопряжения. Ничего не удалено.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = Bluetooth открыт для других программ. Ничего не сопряжено.
