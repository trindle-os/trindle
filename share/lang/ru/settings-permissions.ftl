# machine translated (Russian), not yet reviewed by a person.

# Name of the Permissions page, in the page list and as its heading.
# SAFETY: needs a human review before it ships
settings-permissions-title = Разрешения

# Words people may search for to find the Permissions page, separated by spaces.
settings-permissions-keywords = разрешения разрешить конфиденциальность flatpak flathub песочница интернет сеть файлы звук микрофон камера bluetooth уведомления плагины deb x11 xwayland старые программы steam wine java экран терминал компьютер thunderbolt usb4 док устройства

# Red words when a permission could not be changed and nothing more is known.
settings-permissions-not-changed = Не удалось изменить разрешение. Повторите попытку.

# Words beside a plugin when its change was saved but the plugin could not be started again.
settings-permissions-plugin-not-restarted = Сохранено, но Trindle не смогла перезапустить плагин. Изменение вступит в силу при следующем запуске.

# Said beside an app, plugin or switch once a permission change is saved.
settings-permissions-saved = Сохранено
settings-permissions-version-and-note = { $version }. { $note }
settings-permissions-next-opening = Сохранено. Подействует со следующего открытия.

# A permission's name and what is true with it off, one after another in a card's help text: { $title } is the permission, { $words } what it means.
settings-permissions-title-and-words = { $title }: { $words }

# Under the Allow older programs switch.
settings-permissions-older-why = Каждая работает отдельно. Если выключено, они не открываются.

# Heading of the card with the switch for older programs.
settings-permissions-older = Старые программы

# Label and tip of the switch that lets older programs open.
settings-permissions-allow-older = Открывать старые программы

# Help text on the Thunderbolt and USB4 card when the ports only carry screens.
settings-permissions-lets-in-screens = Порты только для экранов, поэтому ни одно устройство не получит доступ к памяти компьютера. Спрашивать не о чем.

# Help text on the Thunderbolt and USB4 card when the ports only carry USB and screens.
settings-permissions-lets-in-usb = Порты только для USB и экранов, поэтому ни одно устройство не получит доступ к памяти компьютера. Спрашивать не о чем.

# Help text on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-lets-in-all = Порты подключают любое устройство, поэтому спрашивать не о чем. Решает прошивка компьютера.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry screens.
settings-permissions-short-screens = Порты используются только для экранов.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry USB and screens.
settings-permissions-short-usb = Порты используются только для USB и экранов.

# Under Nothing to ask on the Thunderbolt and USB4 card, when the firmware lets every device in.
# SAFETY: needs a human review before it ships
settings-permissions-short-firmware = Прошивка подключает любое устройство.

# Under a package's name: its version number is { $v }.
settings-permissions-version = Версия { $v }

# Under a plugin's name when it asks for nothing: its version number is { $v }.
settings-permissions-version-asks-nothing = Версия { $v }. Ничего не запрашивает.

# Under a plugin's name, with no full stop, since more may follow: its version number is { $v }, and { $notes } lists what it may do that matters most, such as "it can act as you and it can type into your windows".
settings-permissions-version-notes = Версия { $v }: { $notes }

# Under a plugin's name: the words so far are { $sub }, then the ports it listens on in { $detail }.
settings-permissions-sub-listen = { $sub }. { $detail }

# Red words when a Thunderbolt or USB4 device could not be forgotten.
settings-permissions-not-forgotten = Не удалось удалить устройство. Повторите попытку.

# Heading of the Thunderbolt and USB4 card.
settings-permissions-thunder = Thunderbolt и USB4

# Help text of the Thunderbolt and USB4 card: { $about } is a further sentence, or nothing.
settings-permissions-thunder-about = Разрешённые устройства Thunderbolt и USB4 всегда подключаются без вопроса. Чтобы вопрос появился снова, удалите устройство. { $about }

# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-ports = Порты

# Under The ports while the Thunderbolt and USB4 card is read.
settings-permissions-reading-ports = Проверяем порты…

# Heading of a line on the Thunderbolt and USB4 card.
# SAFETY: needs a human review before it ships
settings-permissions-devices-allowed = Разрешённые устройства

# Under a line of the Thunderbolt and USB4 card while it is read.
settings-permissions-reading = Загрузка…

# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-memory-apart = Защита памяти

# Heading of the line on the Thunderbolt and USB4 card when the computer has no such ports.
settings-permissions-no-ports = Нет портов Thunderbolt и USB4

# Under Devices allowed when the computer has no Thunderbolt or USB4 ports.
settings-permissions-none-plug = Таким способом устройства не подключаются.

# Heading of the line on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-nothing-ask = Спрашивать не о чем

# Under Devices allowed when the ports let every device in themselves.
# SAFETY: needs a human review before it ships
settings-permissions-every-one = Все. Решают сами порты.

# Help text of the Thunderbolt and USB4 card when the computer keeps devices away from memory.
settings-permissions-iommu = Компьютер также не пускает устройства к остальной памяти, поэтому риск меньше. Удалённое устройство остаётся подключённым, пока его не отключат.

# Help text of the Thunderbolt and USB4 card when the computer does not keep devices away from memory.
settings-permissions-no-iommu = Удалённое устройство остаётся подключённым, пока его не отключат. При повторном подключении вопрос появится снова.

# Heading of the line on the Thunderbolt and USB4 card that lists the devices.
settings-permissions-asked-before = Вопрос о новых устройствах

# Red words when the list of allowed Thunderbolt devices could not be read: the reason is { $why }.
settings-permissions-devices-not-read = Не удалось прочитать список разрешённых устройств: { $why }

# Shown when no Thunderbolt or USB4 device has been allowed always.
settings-permissions-no-device = Разрешённых устройств пока нет

# Tip of the button that forgets an allowed Thunderbolt or USB4 device.
settings-permissions-forget-device = Убрать устройство

# Name given to a Thunderbolt or USB4 device that has none.
settings-permissions-a-device = Устройство Thunderbolt

# Under an allowed device's name when its maker is not known.
# SAFETY: needs a human review before it ships
settings-permissions-may-always = Всегда может подключаться

# Under an allowed device's name: the maker is { $vendor }.
# SAFETY: needs a human review before it ships
settings-permissions-made-by = Производитель: { $vendor }. Всегда может подключаться.

# Headline while the list of apps is being read.
settings-permissions-reading-apps = Проверяем, что могут использовать приложения…

# Headline while Flatpak is still answering: how many apps are listed.
settings-permissions-reading-each =
    { $n ->
        [one] Проверяем, что могут использовать приложения (всего { $n })…
        [few] Проверяем, что могут использовать приложения (всего { $n })…
        [many] Проверяем, что могут использовать приложения (всего { $n })…
       *[other] Проверяем, что могут использовать приложения (всего { $n })…
    }

# Headline when no app or plugin is kept in a box of its own.
settings-permissions-no-apps = Нет приложений и плагинов в собственной изолированной среде

# Headline when exactly one app is kept in a box of its own.
settings-permissions-one-app = Одно приложение работает в собственной изолированной среде и может использовать только то, что разрешено в «Разрешениях».

# Headline: how many apps and plugins are kept in a box of their own.
settings-permissions-many-apps =
    { $n ->
        [one] { $n } приложение или плагин работает в собственной изолированной среде и может использовать только то, что разрешено в «Разрешениях».
        [few] Приложений и плагинов: { $n }. Каждое работает в собственной изолированной среде и может использовать только то, что разрешено в «Разрешениях».
        [many] Приложений и плагинов: { $n }. Каждое работает в собственной изолированной среде и может использовать только то, что разрешено в «Разрешениях».
       *[other] Приложений и плагинов: { $n }. Каждое работает в собственной изолированной среде и может использовать только то, что разрешено в «Разрешениях».
    }

# Heading of the card for apps from Flathub.
settings-permissions-flathub-apps = Приложения из Flathub

# Heading of the card for programs installed in their own folder.
settings-permissions-own-folder = В собственной папке

# Heading of the card for plugins.
settings-permissions-plugins = Плагины

# Heading of the card for AppImages.
settings-permissions-appimages = AppImage

# Heading of the card for programs started from Folders.
settings-permissions-from-folders = Запущены из Folders

settings-permissions-other = Другие настройки

# Under a kind of app on the Permissions page when none is installed.
settings-permissions-none-installed = Ничего не установлено

# Under a kind of app on the Permissions page when none has been run.
settings-permissions-none-run = Пока нет

# Help text of the Plugins card (the information button).
settings-permissions-plugins-about = Плагины сначала ограничены, и разрешить можно только то, что плагин запрашивает. Фоновый плагин сразу перезапускается после изменения.

# Typing codes card: every short code Trindle swaps for words as words are typed.
settings-permissions-codes = Коды для набора

settings-permissions-codes-about = Короткие коды, которые Trindle заменяет словами при наборе. Для каждого указан плагин, которому он принадлежит.

settings-permissions-codes-none = Активных кодов нет

# Button on a plugin's row: stops that plugin's codes.
# SAFETY: needs a human review before it ships
settings-permissions-codes-off = Отключить коды плагина { $name }

settings-permissions-codes-count =
    { $n ->
        [one] { $n } код, { $id }
        [few] { $n } кода, { $id }
        [many] { $n } кодов, { $id }
       *[other] { $n } кода, { $id }
    }

# A code's second line: what it types and who owns it.
settings-permissions-code-types = Вводит «{ $words }» для { $name }

settings-permissions-codes-more =
    { $n ->
        [one] Активен ещё { $n } код
        [few] Активны ещё { $n } кода
        [many] Активны ещё { $n } кодов
       *[other] Активны ещё { $n } кода
    }

# Line on the typing codes card when the plugins folder could not be read: the list may be missing codes.
# SAFETY: needs a human review before it ships
settings-permissions-codes-unread-line = Не удалось прочитать папку плагинов

# Red words under that line.
# SAFETY: needs a human review before it ships
settings-permissions-codes-unread = Не удалось прочитать папку плагинов, поэтому в списке могут отсутствовать некоторые коды.

settings-permissions-kind-tip = Тип приложения

# Heading of the card for programs that are not in a box.
settings-outside-heading = Вне изолированной среды

# Help text of that card (the information button): what Trindle can and cannot do for them.
settings-outside-about = Trindle проверяет каждые несколько секунд и сообщает о найденном. Trindle не может остановить такие программы и может пропустить ту, что работает лишь мгновение. Программы в изолированной среде могут использовать только то, что она разрешает.

# Label of the switch for the notice about the network.
settings-outside-network = Уведомлять об использовании сети

# Label of the switch for the notice about the person's files.
settings-outside-files = Уведомлять о доступе к файлам

# Tip of the round button that makes a program be said again; { $name } is the program.
settings-outside-forget = Убрать «{ $name }»

# Under a program marked fine for the network.
settings-outside-fine-network = Об использовании сети не сообщается.

# Under a program marked fine for the person's files.
settings-outside-fine-files = Об открытых файлах не сообщается.

# The line in the card when no program is marked fine.
settings-outside-no-fine = Нет игнорируемых программ

# Heading of the card for downloaded files.
settings-downloads-heading = Скачанные файлы

# Help text of that card (the information button).
settings-downloads-about = Файлы в «Загрузках» и файлы, которые браузер пометил как скачанные, открываются в изолированной среде. Программа, которая открывает такой файл, получает только его, только для чтения, без интернета и папок. Собственная кнопка «Открыть» в браузере сюда не относится, так как запускает программу сама.

# Label of the switch that opens downloaded files in a box.
settings-downloads-box = Открывать в изолированной среде

# Tip of the switch that opens one type of downloaded file as normal; { $kind } is the type, such as pdf.
settings-downloads-normal = Открывать файлы { $kind } как обычно

# Name of a file type in the list; { $kind } is the ending, such as pdf.
settings-downloads-type = Файлы { $kind }

# The line in the card when no downloaded file has been opened in a box yet.
settings-downloads-none = Типов файлов пока нет

# Behind the i beside a box's folders switch (AppImages and programs started from Folders); "this" and "it" are that switch.
settings-permissions-files-off-about = Когда это выключено, приложение получает только открытый в нём файл. Чтобы сохранять в другое место, это нужно включить.
